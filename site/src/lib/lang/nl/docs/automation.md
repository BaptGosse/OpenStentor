# Automatisering en bediening op afstand

Elke bediening van de console kan worden geautomatiseerd, en meerdere programma’s kunnen er tegelijk gebruik van maken.
Slechts één proces praat met de console: de app. Zolang die draait, lopen de opdrachtregel en elk
ander programma via zijn **lokale socket**; draait de app niet, dan opent de opdrachtregel de
console zelf. Dezelfde opdrachten zijn beschikbaar, als je ze inschakelt, via **WebSocket** en
**OSC**, en de **MIDI**-padtriggers van de console kunnen elk ervan starten.

- Versie van de interface: **1** (`api.version`). Ze verandert alleen als er iets wordt verwijderd of
  iets een andere betekenis krijgt; nieuwe methoden en nieuwe velden kunnen op elk moment verschijnen, dus clients moeten
  velden die ze niet kennen negeren.
- Opdrachten gebruiken namen die mensen begrijpen: een kanaal is een getal van 1 tot 9 of een naam, een pad is een bank en een
  pad, geteld vanaf 1. Ruwe paden in de toestandsboom van de console zijn nooit nodig.

## Opdrachtregel

```
openstentor                              # opent de toepassing (een tweede start toont het eerste venster)
openstentor info | channels | pads | recordings
openstentor channel 3 mute [on|off|toggle]      # kanaal 3, of V1, V2, "Combo 1", of de naam die je eraan gaf
openstentor channel Alice mute                  # een kanaal dat je op de pagina Kanalen Alice noemde
openstentor channel 3 unmute
openstentor channel 2 listen [on|off|toggle]    # alleen fysieke kanalen
openstentor channel V2 level 80%                # alleen virtuele faders (7 tot en met 9); 0.8 werkt ook
openstentor mute-all [on|off|toggle]            # alle kanalen tegelijk, voor een noodgeval
openstentor pad press BANK PAD
openstentor pad shown PAD                       # een pad van de bank die de console nu toont
openstentor pad save BANK PAD [--cut] [--output DIR]   # bewaart het geluid van een pad op deze computer
openstentor sound play NAME                     # een tegel van het soundboard van deze computer, ongeacht hoofdletters
openstentor sound stop [NAME]                   # een tegel, of alle geluiden van deze computer
openstentor sound list                          # de tegels, pagina voor pagina
openstentor bank select N | next | previous
openstentor record start|pause|resume|stop|toggle|marker|status
openstentor show list | save [--include-credentials] [--output DIR]   # (ook: save-show)
openstentor param list | get NAME | set NAME VALUE
openstentor watch [--topic T]... [--channel C]... [--meters [HZ]]
openstentor midi devices | monitor | note CHANNEL NOTE [--velocity V] [--duration MS]
openstentor consoles                                    # alle consoles, met de namen die --console aanneemt
openstentor raise
openstentor raw get|set PATH NAME [VALUE] --unsafe     # alleen voor ontwikkelaars
openstentor raw watch                                   # elke wijziging van een eigenschap (console naar zichzelf)
openstentor realign                                     # zegt welke niveaus niet die van de fader zijn
openstentor completions bash|zsh|fish|elvish|powershell
openstentor man                                         # manpagina op de standaarduitvoer
```

`--console NAME|KEY` kiest een console wanneer er meerdere zijn aangesloten, zie [Meerdere
consoles](#several-consoles). `--json` toont het resultaat van elke opdracht als JSON, `--demo` gebruikt de gesimuleerde console (`--demo duo` de gesimuleerde RØDECaster Duo, `--demo pro-ii` of `--demo` alleen de Pro II) (en de
demosocket van de app, als een demo-app draait). Herhaal `--demo` om meerdere
consoles tegelijk te simuleren: `--demo pro-ii --demo duo`. Afsluitcodes: 0 gelukt, 1 mislukt, 2 verkeerd
gebruik. `--page PAGE`, `--screenshot FILE` en `--theme light|dark|system` gelden nog steeds voor de app
zonder opdracht. `--demo` en `--screenshot` zijn licht zonder `--theme`, wat de computer ook instelt.

Installeer de shell-aanvullingen en de man-pagina bijvoorbeeld zo:

```
openstentor completions bash > ~/.local/share/bash-completion/completions/openstentor
openstentor man > ~/.local/share/man/man1/openstentor.1
```

`set PATH NAME VALUE` is nu `raw set PATH NAME VALUE --unsafe`, en de oude uitvoer van `watch` is
`raw watch`; `watch` toont de gebeurtenissen voor mensen hieronder.

## Lokale socket

`$XDG_RUNTIME_DIR/openstentor.sock` (`openstentor-demo.sock` voor `--demo`, `openstentor-demo-duo.sock` voor `--demo duo`, bij meerdere worden de namen aaneengevoegd; `OPENSTENTOR_SOCKET`
overschrijft het pad). JSON-RPC 2.0, één JSON-bericht per regel, UTF-8. Regels zijn beperkt tot 64 KiB.
Een client die te langzaam leest (256 berichten achter) of een te lange regel verstuurt, wordt losgekoppeld.
Verzoeken zonder `id` zijn notificaties en krijgen geen antwoord.

```
-> {"jsonrpc":"2.0","id":1,"method":"channel.mute","params":{"channel":3,"muted":true}}
<- {"jsonrpc":"2.0","id":1,"result":{"ok":true}}
-> {"jsonrpc":"2.0","id":2,"method":"channel.mute","params":{"channel":42,"muted":true}}
<- {"jsonrpc":"2.0","id":2,"error":{"code":-32001,"message":"channel 42 does not exist; channels are numbered 1 to 9","data":{"code":"unknown_channel"}}}
```

Schrijfopdrachten worden voor de console in de wachtrij gezet en meteen beantwoord; lees de toestand (of abonneer je op gebeurtenissen)
om het effect te zien, dat de console enkele milliseconden later bevestigt. Batchverzoeken worden niet
ondersteund.

### Methoden

| Methode | Parameters | Resultaat |
|---|---|---|
| `api.version` | geen | `{api_version, app, app_version}`; op de lokale socket ook `program`, de kopie die antwoordt, en `folder`, waar die haar bestanden bewaart |
| `consoles.list` | geen | `[{number, name, model, state, shown}]`, met `key` op de lokale socket |
| `state.get` | geen | verbinding, console, `channels[]`, huidige padbank, recorder |
| `channels.list` | geen | `[{channel, label, name, title?, virtual, muted, listening, level}]`; `title` is de naam die aan het kanaal is gegeven, ontbreekt als er geen is |
| `channel.mute` | `channel`, `muted` | `{ok}` |
| `channel.listen` | `channel`, `on` (fysieke kanalen) | `{ok}` |
| `channel.level` | `channel`, `level` 0 tot 1 (alleen virtuele faders) | `{ok}` |
| `pads.list` | geen | `[{bank, pad, kind, name, active, file}]` |
| `pad.press` | `bank` 1 tot 8, `pad` 1 tot 8 | `{ok}` |
| `pad.save` | `bank`, `pad`, `cut` (false), `output` (alleen lokale socket) | `{folder, files[], skipped[]}`; bestandspaden alleen op de lokale socket |
| `bank.select` / `bank.step` | `bank` / `step` (+1, -1) | `{ok}` |
| `recorder.get` | geen | `{state, elapsed_ms, destination, remaining_s}` |
| `recorder.start` `pause` `resume` `stop` `marker` | geen | `{ok}` |
| `recordings.list` | geen | opslagvolumes, recorder, opnames |
| `shows.list` | geen | `[{name, exported_at, firmware, credentials_removed, file, path}]` |
| `show.save` | `include_credentials` (false), `output` (alleen lokale socket) | `{file, path}` |
| `param.list` / `param.get` / `param.set` | `name` [, `value`] | zie hieronder |
| `midi.note` | `channel` 1 tot 16, `note`, `velocity` (100), `duration_ms` (100, max 5000) | `{ok}` |
| `app.show` | geen | `{ok}`, haalt het venster naar voren |
| `sounds.list` | geen | `{output, pages: [{page, name, tiles: [{name, mode, volume, playing, gone, file}]}]}`; `file` alleen op de lokale socket |
| `sound.play` | `name` | `{ok}`: drukt op de tegel van het soundboard die `name` heet; er is geen console nodig |
| `sound.stop` | `name` (zonder naam alle geluiden) | `{ok, stopped}` |
| `events.subscribe` / `events.unsubscribe` | zie Gebeurtenissen | `{subscribed}` |
| `raw.get` / `raw.set` | `path`, `name` [, `value`], `unsafe: true` | alleen lokale socket |

`channel` is een getal (`3`) of een naam: het label (`"V1"`), de naam die je het kanaal op de pagina Kanalen gaf
(`"Alice"`) of wat het kanaal afspeelt (`"Combo 1"`); hoofdletters maken niet uit. Een getal betekent altijd de
positie, ook als een kanaal dat getal als naam kreeg. Eerst wordt naar het label gekeken; past dat nergens op, dan
tellen de naam die aan een kanaal is gegeven en wat een kanaal afspeelt samen: een naam die aan het ene kanaal is
gegeven en door een ander wordt afgespeeld, geeft dus `ambiguous_channel`, zoals elke naam die bij meerdere kanalen
past. De namen die aan kanalen zijn gegeven blijven op de computer: ze worden nooit naar de console geschreven, en de
console waarnaar wordt gevraagd bepaalt welke namen tellen (`--console`).

Een **niveau** kan alleen op virtuele faders worden ingesteld. Het niveau van een fysiek kanaal volgt zijn hardwarefader;
het vanuit een programma schrijven bleek op een echte console het geluid af te kappen, dus het wordt geweigerd.
`raw.set` weigert ook `mixLevelWithAnchor`.

Een ruwe schrijfactie op `channelInputSource` wordt gecontroleerd zoals de pagina Kanalen de keuze van een bron
controleert. Zonder `unsafe: true` (`--unsafe`) noemt de fout de reden wanneer de bron op twee kanalen tegelijk zou
staan of meteen bij aankomst te horen zou zijn (fader omhoog, kanaal in luistermodus, een eigen niveau in een mix, of
een fader waarvan de console de stand niet doorgeeft). Met die vlag wordt de schrijfactie ongewijzigd uitgevoerd: ruwe
toegang haalt nooit een bron van een ander kanaal af.

`recorder.start` vraagt een stilstaande recorder, `pause` een opnemende, `resume` een gepauzeerde, `stop`
en `marker` een lopende; al het andere is `wrong_state` (geen schakelaar die het tegenovergestelde doet
van wat je bedoelde). De recorderopdrachten drukken op de opnameknop zoals de console dat doet;
hun effect op een echte console is nog niet gecontroleerd.

### OBS, uitzenden, het netwerk en de mixes

Deze methoden gaan over de applicatie, niet over een console: ze nemen geen `console`, antwoorden hetzelfde met twee consoles en de opdrachtregel antwoordt `not_running` als de applicatie niet draait. `obs.scene`, `obs.transition` en `obs.studio` vragen OBS via zijn WebSocket-server, met het adres en wachtwoord van OBS, Scènes en pads; `obs.state` en het onderwerp `obs` zeggen wat de applicatie van OBS weet zolang ‘OBS bedienen’ aan staat. `streaming.state`, `streaming.start` en `streaming.stop` sturen de radiobestemmingen van Uitzenden, Radio net als zijn toetsen. `lan.state`, `lan.share` en `lan.output` zijn de schakelaars van Uitzenden, Lokaal netwerk, met dezelfde controles. `mixes.list`, `mix.strip`, `mix.create`, `mix.channels`, `mix.effect` en `mix.offer` lezen en wijzigen de mixes van Uitzenden, Mixes, die de virtuele kanalen van de pagina Computer zijn; ze schrijven nooit naar de console en geen enkele verwijdert een mix. Volledige voorbeelden staan op de [Engelse pagina](https://github.com/BaptGosse/OpenStentor/blob/main/docs/automation.md).

### Composities

Een compositie is een benoemde lijst stappen die één druk uitvoert. `compositions.list` somt ze op, `composition.run` neemt `id` of `name`, `composition.stop` beëindigt de lopende na haar huidige stap en `composition.answer` beantwoordt de vraag van een stap ‘Vragen voor je doorgaat’. Het onderwerp `compositions` stuurt de toestanden `started`, `step`, `waiting`, `failed`, `done`, `stopped` en `declined`. Opdrachtregel: `openstentor composition list`, `composition run Pauze`, `composition stop`.

### Meerdere consoles

Elke methode die een console betreft, neemt naast haar eigen parameters ook `console` aan: de naam die de app toont
(hoofdletters maken niet uit), het nummer uit `consoles.list`, de eerste tekens (minstens 4) van de
sleutel, of een woord uit de naam dat geen enkele andere console heeft (`duo`). `param.set` met `"console": "studio"` geldt voor die ene, wat het venster ook toont.

Zonder `console` gaat een opdracht naar de console die het hoofdvenster toont. Zijn er twee consoles aangesloten,
dan wordt wat niet kan worden teruggedraaid (`recorder.*` die schrijven, `param.set`, `raw.set`, `realign`) geweigerd
met `ambiguous_console` en de lijst met namen. Een naam die niemand heeft, geeft `unknown_console`.

Gebeurtenissen dragen `console`, de naam van de console waar ze vandaan komen. `events.subscribe` volgt de getoonde
console: na een wissel wordt de hele toestand ervan verstuurd. Met `"console": "studio"` volgt het die ene,
met `"console": "*"` alle consoles.

### Benoemde parameters

`param.get`/`param.set` geven de nuttige waarden vaste namen. `param.list` somt ze op:

| Naam | Type | Schrijfbaar |
|---|---|---|
| `console.device`, `console.firmware`, `console.show`, `connection.state` | tekst | nee |
| `recorder.state`, `recorder.elapsed_ms` | tekst, geheel getal | nee |
| `pads.bank` | geheel getal 1 tot 8 | ja |
| `channel.<n>.label` | tekst | nee |
| `channel.<n>.mute`, `channel.<n>.listen` | booleaanse waarde | ja |
| `channel.<n>.level` | getal 0 tot 1 | ja, virtuele faders |
| `pad.<bank>.<pad>.name`, `pad.<bank>.<pad>.active` | tekst, booleaanse waarde | nee |

`<n>` is een getal of een naam zonder punt. Booleaanse waarden accepteren `true`/`false`, `on`/`off`, `1`/`0`.

### Gebeurtenissen

`events.subscribe` met `topics` (leeg: alles behalve niveaumeters), `channels` (leeg: alle) en
`meters_hz` (1 tot 30, standaard 10) maakt van de verbinding een gebeurtenissenstroom. Gebeurtenissen zijn
notificaties `{"jsonrpc":"2.0","method":"event","params":{"topic":...}}`:

| Onderwerp | Velden | Wanneer |
|---|---|---|
| `connection` | `state`, `detail` | de verbinding met de console verandert: `searching`, `connecting`, `resyncing`, `connected`, `demo`, `no_access`, `busy`, `protection_needed`, `unsupported`, `failed` |
| `channel` | het hele kanaal zoals in `channels.list` | mute, listen, niveau (wijzigingen boven 0,4 %) of naam |
| `pad` | `bank`, `pad`, `name`, `active` | een pad start of stopt, of krijgt een andere naam |
| `bank` | `bank` | de bank die de console toont, verandert |
| `recorder` | als `recorder.get` | toestandswijziging, en elke seconde tijdens het opnemen |
| `meters` | `channels[9]` en `main`, elk `{peak_db, rms_db, clip}` | alleen op verzoek, hoogstens `meters_hz` per seconde |

De niveaumeters komen van de audio-opname van de console door de app; `watch` zonder de
app kan ze niet tonen.

### Foutcodes

De tekenreeks `error.data.code` en het JSON-RPC-nummer veranderen nooit:

De codes, elk met zijn nummer: `parse_error` -32700, `invalid_request` -32600,
`method_not_found` -32601, `invalid_params` -32602, `internal` -32603, `not_connected` -32000,
`unknown_channel` -32001, `ambiguous_channel` -32002, `unknown_pad` -32003, `unknown_parameter` -32004,
`read_only` -32005, `not_allowed` -32006, `wrong_state` -32007, `timeout` -32008, `too_large` -32009,
`unsupported` -32010, `failed` -32011, `not_running` -32012, `unknown_console` -32013 en
`ambiguous_console` -32014,
`unknown_sound` -32015.

## Voorbeelden

### Shell

```bash
sock="$XDG_RUNTIME_DIR/openstentor.sock"
echo '{"jsonrpc":"2.0","id":1,"method":"channels.list"}' | socat - UNIX-CONNECT:"$sock" | jq '.result[] | select(.muted)'

openstentor channel 3 mute toggle
openstentor --json record status | jq -r .state
openstentor watch --topic recorder | while read -r line; do notify-send "OpenStentor" "$line"; done
```

### Python (alleen de standaardbibliotheek)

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
while True:                       # gebeurtenissen komen binnen als notificaties
    message = json.loads(oc.file.readline())
    print(message["params"])
```

### OBS

De toepassing serveert zelf een dock voor OBS. Zet op de OBS-pagina **Dock in OBS** aan en druk op „Kopiëren”. Open dan in OBS het menu Docks, Aangepaste browserdocks, geef het dock een naam, plak het adres en klik op Toepassen. Het dock toont van boven naar beneden een statusregel; de scènes, de scène die uitzendt gemarkeerd en in studiomodus de preview gemarkeerd met een Take-knop (een zin vervangt ze zolang „OBS bedienen” uit staat of OBS niet verbonden is); de pads van de bank met hun kleuren en namen, plus vorige en volgende bank; de recorder van de console (tijd, start, stop, marker); en een dempknop voor elk kanaal. Het is donker zoals OBS, licht als het systeem dat vraagt, verbindt zichzelf opnieuw en laat een vastgehouden pad los als OBS de focus verliest.

Onder Linux heeft OBS deze docks alleen met X11. Onder Wayland ontbreekt het menu: plak het adres in een browservenster en houd dat naast OBS open, de pagina is dezelfde. Gestart met `QT_QPA_PLATFORM=xcb` gebruikt OBS X11, maar de OBS van Fedora 44 (32.1.1) sluit dan bij het starten zodra er een browserdock is. Het dock is geprobeerd in de OBS 32.2.0 van de makers onder Ubuntu, met de gesimuleerde console.

Het dock is een eigen pagina en staat standaard uit (`obs_dock_enabled`). Het luistert alleen op `127.0.0.1`, wat `bridge_listen` ook zegt, op poort 9176 (`obs_dock_port`, zichtbaar in de geavanceerde modus). Het adres is `http://127.0.0.1:9176/dock?key=<geheim>`. Het geheim is van het dock zelf en staat in `obs-dock-key` in de configuratiemap (alleen door jou leesbaar). Het is niet het API-token en geen gekoppelde telefoon, en het komt in geen enkel logboek, rapport of antwoord voor. De pagina en haar WebSocket (`/dock/ws`) antwoorden er zonder met 401. „Nieuw adres” maakt een nieuw geheim en verbreekt de geopende docks meteen, en het dock uitzetten verbreekt ze ook. Het dock mag `state.get`, `channels.list`, `pads.list`, `recorder.get`, `channel.mute`, `pad.press`, `pad.hold`, `bank.select`, `bank.step`, `recorder.start`, `recorder.stop`, `recorder.marker`, `obs.state`, `obs.scene`, `obs.transition` en `obs.studio` aanroepen en zich abonneren op de onderwerpen `connection`, `channel`, `pad`, `bank`, `recorder` en `obs`; al het andere is `not_allowed`.

Voor een eigen dock laad je in hetzelfde menu een eigen pagina, bijvoorbeeld geserveerd met `python3 -m http.server --bind 127.0.0.1` (de oorsprong van de pagina moet `localhost`, `127.0.0.1` zijn of in de voorkeuren staan). Schakel eerst de WebSocket in en kopieer het token uit `~/.config/openstentor/api-token`:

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

Start de recorder van de console met OBS, in een OBS-Python-script (Hulpmiddelen, Scripts):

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

- Het eenvoudigst: de actie **System, Open** met `openstentor channel 3 mute toggle`, of
  `openstentor pad press 1 4`. Elke druk start een korte opdracht die met de draaiende
  app praat.
- Met terugkoppeling (een toets die de mutestatus toont): Bitfocus Companion met een algemene OSC- of
  WebSocket-verbinding, met de adressen en berichten hieronder.

### Stream Deck en bedieningsvlakken (Companion)

`integrations/companion/` bevat een module voor [Bitfocus Companion](https://bitfocus.io/companion), die een Stream Deck (en andere vlakken) tot bedieningsvlak van de console maakt. Hij praat met de WebSocket van de applicatie (Instellingen, Afstandsbediening; poort 9171 en token uit `~/.config/openstentor/api-token`). Acties: dempknoppen, virtuele faders, pads, banken, recorder, soundboard, OBS, uitzenden, netwerkdelen en kanalen van een mix. Terugkoppelingen, variabelen en presets zijn er ook; wat de API niet biedt, kan geen toets zijn. Details: `integrations/companion/README.md`.

## WebSocket

Standaard uit. Schakel hem in bij de voorkeuren (`websocket_enabled`); hij luistert op
`bridge_listen` (standaard `127.0.0.1`) en `websocket_port` (standaard 9171).

- JSON-RPC over tekstframes, dezelfde methoden en gebeurtenissen als de socket; één bericht per frame, hoogstens 64 KiB.
- Het **token is verplicht**: `ws://127.0.0.1:9171/?token=...` of `Authorization: Bearer ...`. Het wordt
  één keer aangemaakt, alleen door jou leesbaar, in `~/.config/openstentor/api-token`; verwijder het bestand en
  start opnieuw om het te wijzigen.
- Een verzoek met een `Origin`-header (een webpagina) wordt geweigerd, tenzij de host `localhost`,
  `127.0.0.1` of `[::1]` is, of de oorsprong in `websocket_origins` staat.
- Niet beschikbaar via het netwerk: `raw.*`, `show.save` met `output`, bestandspaden in antwoorden.

## Afstandsbediening met een telefoon

Een pagina die de applicatie aanbiedt voor een telefoon of tablet op hetzelfde netwerk, zonder iets te installeren. Ze staat standaard uit: zet ‘Bediening op afstand met een telefoon of tablet’ aan in Instellingen, Afstandsbediening; de pagina staat dan op `http://<adres van deze computer>:9173/remote`. Het koppelen vraagt de code van 6 cijfers uit de Instellingen (één keer geldig, 10 minuten, 5 pogingen) en geeft een token van 256 bit dat de telefoon bewaart; de computer bewaart alleen de vingerafdruk, voor hoogstens 16 apparaten, en ‘Gekoppelde apparaten vergeten’ wist ze. Een gekoppeld token mag alleen een vaste lijst methoden aanroepen (toestand, kanalen, pads, recorder, uitzenden). Het verkeer is gewoon HTTP: gebruik een netwerk dat je vertrouwt.

## Het geluid delen op het lokale netwerk

De mix van de console kan op het lokale netwerk worden aangeboden als HTTP-, RTP- of VBAN-stream: Uitzenden, Lokaal netwerk, en de methoden `lan.state`, `lan.share` en `lan.output` hierboven. Zie [local-network.md](https://github.com/BaptGosse/OpenStentor/blob/main/docs/local-network.md).

## OSC

Standaard uit (`osc_enabled`), UDP op `bridge_listen` en `osc_port` (standaard 9172). Adressen:

| Adres | Argumenten | Effect |
|---|---|---|
| `/openstentor/channel/<n>/mute` | 1 of 0 (`i`, `T`, `F`) | muten, mute opheffen |
| `/openstentor/channel/<n>/listen` | 1 of 0 | luisteren aan of uit |
| `/openstentor/channel/<n>/level` | float 0 tot 1 | niveau van een virtuele fader |
| `/openstentor/pad/<bank>/<pad>` | geen, of niet nul | een pad indrukken (het loslaten met 0 wordt genegeerd) |
| `/openstentor/bank` | geheel getal 1 tot 8 | de bank kiezen |
| `/openstentor/bank/next`, `/openstentor/bank/previous` | geen | een stap |
| `/openstentor/recorder/start`, `pause`, `resume`, `stop`, `marker` | geen | recorder |
| `/openstentor/show/save` | geen | de show opslaan |
| `/openstentor/sync` | geen | elke waarde terugsturen naar de afzender |
| `/openstentor/console/<name>/…` | zoals hierboven | dezelfde adressen voor één console, zoals `/openstentor/console/studio/channel/1/mute` |

`<name>` is de naam van de console in kleine letters met `-` tussen de woorden, het nummer, of het
begin van de sleutel. De adressen zonder naam zijn voor de getoonde console, behalve de recorder, die
de naam nodig heeft als er meerdere consoles zijn aangesloten.

Terugkoppeling gaat naar `osc_feedback` (`host:port`) of, als dat leeg is, naar elke afzender van de laatste minuut
(hoogstens 8): `/openstentor/channel/<n>/mute|listen` (`i`), `/level` (`f`),
`/openstentor/pad/<bank>/<pad>/active` (`i`), `/openstentor/bank` (`i`),
`/openstentor/recorder/state` (`s`) en `/elapsed` (`i`, ms), `/openstentor/connection` (`s`).
Een geweigerde opdracht wordt beantwoord met `/openstentor/error` en een tekst. Bundels worden geaccepteerd.

## MIDI

De console is een class-compliant USB-MIDI-apparaat ("RODECaster Pro II MIDI 1"). OpenStentor gebruikt
rechtstreeks het ruwe ALSA-MIDI-apparaatbestand `/dev/snd/midiC<card>D0`, gevonden via
`/proc/asound/cards`: geen bibliotheek, geen ALSA-headers bij het bouwen, geen `unsafe`, niets te installeren,
en het vindt de console terug nadat hij is losgekoppeld. (Een koppeling met de crate `midir` is
overwogen: die vraagt de ALSA-ontwikkelheaders en `pkg-config` om te bouwen.) Het apparaatbestand moet
voor jou leesbaar zijn, wat bij een desktopsessie het geval is; de poort kan door één programma tegelijk worden gebruikt,
dus `openstentor midi monitor` en de koppelingen sluiten elkaar uit.

`openstentor midi monitor` toont wat de console verstuurt: stel de MIDI-trigger van een pad in op de console
(of op de pagina Pads) zodat hij een noot verstuurt, druk erop en lees het kanaal en het nummer af. Voeg daarna koppelingen toe
aan `~/.config/openstentor/preferences.json`:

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

Een trigger is `note_on`, `note_off`, `control_change` of `program_change` met het `number`, en
eventueel het `channel` (1 tot 16) en de `value` (velocity of waarde van de regelaar). `api` voert elke
opdracht uit dit document uit. `shell` start `program` met `args` **zonder shell** (dus geen
aanhalingstekens, geen `&&`, geen pipes: schrijf een script en roep dat aan), met het bericht in
`OPENSTENTOR_MIDI_KIND`, `_CHANNEL`, `_NUMBER` en `_VALUE`; hoogstens 8 programma’s draaien tegelijk.
Bij meerdere consoles werkt een koppeling op de console waar haar bericht vandaan kwam; `console`, een naam of een
sleutel naast `trigger`, stuurt het naar een andere, en `source`, de hele sleutel van een console, laat haar alleen op
die console reageren. `shell`-programma’s krijgen de naam in
`OPENSTENTOR_CONSOLE`. `midi.note` stuurt noten naar de console, die alleen
iets doet als de console is ingesteld om op MIDI-invoer te reageren. Een koppeling die een pad indrukt of een noot
stuurt, draait niet opnieuw binnen 0,4 seconde, zodat het antwoord van de console haar niet eindeloos start.

### Iets doen op deze computer

Drie extra acties werken op de computer en niet op de console. Ze worden geschreven door de pagina Pads (hieronder) en
kunnen ook met de hand worden geschreven:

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

- `sound` speelt een bestand af met het programma dat de voorbeelden van de bibliotheek afspeelt (`pw-play` op Linux,
  `afplay` op macOS, OpenStentor zelf op Windows). `output` is de naam van een knooppunt van het geluidssysteem, zoals
  `pw-dump` het geeft, en is bij ontbreken de gebruikelijke uitgang: alleen Linux. `volume` loopt van 0 tot 100 (100 bij
  ontbreken), alleen Linux en macOS. `mode` is `toggle` (de standaard: een druk start het geluid, de volgende stopt
  het), `one_shot` (elke druk speelt het vanaf het begin tot het einde) of `hold` (het speelt zolang het pad
  ingedrukt wordt: het pad moet ook het loslaten sturen, wat een note doet met een note off en een controller met elke
  andere waarde dan die van de druk, of met 0 als de trigger geen `value` heeft; het stopt ook als de console
  verdwijnt). Meerdere geluiden spelen tegelijk, hoogstens zestien. Een bestand dat de speler niet kan
  lezen (MP3, bijvoorbeeld) wordt eenmaal met `ffmpeg` omgezet en de kopie blijft in de cachemap.
- `keys` drukt een sneltoets in: de modifiers `Ctrl`, `Alt`, `Shift` en `Super`, dan één toets, zoals `F5`, `Space`,
  `Page Down` of een letter. Het bureaublad moet het toestaan, zie hieronder.
- `stop_sounds` stopt elk geluid dat de koppelingen hebben gestart. Dezelfde actie staat in de lijst van de editor van
  Instellingen, MIDI-koppelingen, als “Alle geluiden van deze computer stoppen”.

Het geluid komt uit de computer, niet uit de console. Om het in de stream te brengen, geef je `output` het knooppunt
van een kanaal van de console (de pagina Computer toont ze): het bereikt dan de mix via de fader die dat kanaal draagt.

Toetsen indrukken gaat op Linux via de RemoteDesktop-portal (`org.freedesktop.portal.RemoteDesktop`), die GNOME en KDE
bieden: OpenStentor vraagt alleen om het toetsenbord, met `persist_mode` 2 (tot het wordt ingetrokken), en bewaart het
herstelteken in `keyboard-token` in de statusmap, zodat het bureaublad één keer vraagt. Daarna stuurt het de
toetssymbolen met `NotifyKeyboardKeysym`, modifiers eerst en als laatste losgelaten. Er wordt niets ingedrukt voordat
de persoon in de padeditor “Toetsen indrukken toestaan” heeft gekozen. Als de toestemming is ingetrokken, kan het
bureaublad het bij een druk één keer vragen; wordt het geweigerd of antwoordt niemand binnen 20 seconden, dan wordt het
herstelteken vergeten en biedt het pad opnieuw “Toetsen indrukken toestaan” aan. Een sneltoets die niet binnen een
seconde kan worden ingedrukt, vervalt, zodat hij niet in een ander venster terechtkomt. Alleen jij kunt het herstelteken
lezen. Op Windows en macOS, en op een bureaublad zonder die portal, doet `keys` niets en de pagina Pads
zegt dat.

Niets hiervan werkt zolang OpenStentor niet draait: de koppelingen worden uitgevoerd door de toepassing, die moet
draaien, op de achtergrond als het venster gesloten is (Instellingen, Op de achtergrond, “Op de achtergrond blijven
draaien”).

### Vanaf een pad

In de editor van een pad met MIDI-trigger kiest “Op deze computer” wat het pad hier doet: niets, een geluid afspelen,
een sneltoets indrukken, een opdracht uitvoeren of een actie van OpenStentor. De keuze is een koppeling van precies
deze lijst: de editor zoekt de koppeling waarvan de trigger antwoordt op het bericht van het pad (het kanaal en het
note- of controllernummer van het pad; voor een pad zonder eigen bericht controller 0 tot 63 op kanaal 1, genummerd
als het pad) en maakt, wijzigt of verwijdert die. Ze verschijnt in Instellingen, MIDI-koppelingen, waar ze kan worden
hernoemd of verwijderd, en een geluid of een sneltoets blijft daar zoals het is. De koppeling heeft de sleutel van de
console in `source`. In de argumenten van een opdracht staat er een met spaties tussen rechte aanhalingstekens.

Iets kiezen zet “De koppelingen uitvoeren” nooit aan: zolang dat uit staat, zegt het pad dat het niets doet en hoeveel
andere koppelingen zouden draaien, met een toets om het aan te zetten. Een onvolledige keuze laat staan wat het pad
deed, en de pagina zegt wat dat is. “Niets” verwijdert de koppeling, en de pagina kan dat ongedaan maken. Elke andere
koppeling die een druk of een loslaten van het pad uitvoert, staat er ook: een die alleen voor dit pad is, kan daar
worden verwijderd; een voor elk kanaal, elke waarde van een controller of, bij meerdere consoles, elke console wijzig je
alleen in Instellingen.

Als twee pads hetzelfde bericht sturen, of een pad dat van de opnametoets (controller 17 op kanaal 1, 1 en dan 0), zegt
de editor dat en biedt het laagste nummer aan dat niets anders stuurt.
Het gebruiken schrijft `padTriggerCustom` en `padTriggerControl` van dat pad met dezelfde schrijfactie als de regels
“Eigen bericht” en “Controller”. De koppeling van een pad volgt zijn bericht als dat in de editor verandert, tenzij een
ander pad het oude of het nieuwe stuurt, of het nieuwe al een koppeling heeft: dan blijft ze op het oude bericht, en de
pagina zegt dat met een toets om haar te verwijderen.

### OBS-scènes vanaf een pad

Een pad kan de scène van OBS Studio wisselen of zijn opname of stream starten en stoppen. OpenStentor praat met de WebSocket-server van OBS 28 en nieuwer (Hulpmiddelen, Instellingen WebSocket-server; poort 4455). In de editor van een pad biedt ‘OBS bedienen’ ‘De OBS-scène wisselen’ en het starten of stoppen van opname en stream; de koppelingen heten `obs_scene`, `obs_recording` en `obs_streaming`. Het wachtwoord staat bij OBS, Scènes en pads, in een bestand dat alleen jij kunt lezen, en komt nooit in een logboek. Een probleem wordt maar één keer gemeld en alles werkt alleen zolang OpenStentor draait.

### Een uitzending draaien met OBS

Het tabblad Scènes en pads van de pagina OBS maakt van de console een kleine videomixer: ‘OBS bedienen’ houdt een verbinding open die scènes, studiomodus, opname, stream en audio-ingangen volgt. De videopads van de console kunnen OBS aansturen en een bank pads kan als scèneschakelaar dienen (koppelingen `obs_switch` en `obs_take`, overgang als cut of fade). De tally licht rood op voor de scène in de lucht en groen voor het voorbeeld. Verder: `obs_source`, `obs_mute`, `obs_replay`, `obs_screenshot`, `obs_virtual_cam`; een virtuele fader kan het volume van een ingang volgen van -100 tot +26 dB. Elk verzoek staat op de [Engelse pagina](https://github.com/BaptGosse/OpenStentor/blob/main/docs/automation.md).

## Het soundboard van deze computer

De pagina Pads heeft twee kanten, „Op de console” en „Op deze computer”. De tweede is een bord met tegels die geluiden
uit de bibliotheek op deze computer afspelen: zoveel tegels als je wilt, in pagina’s die je zelf een naam geeft. Een
tegel heeft een naam, een kleur, een geluid, een volume en een manier van werken: Schakelen (indrukken speelt, nog
eens indrukken stopt), Eenmalig (elke druk speelt het van het begin) of Vasthouden (speelt zolang je indrukt). Een
tegel die speelt, laat zien hoe ver hij is en stopt als je er nog eens op drukt; Esc, de toets „Alle geluiden stoppen”
en de globale sneltoets met dezelfde naam stoppen alles. Bestanden voeg je toe door ze op het bord te slepen, vanuit
de bibliotheek, of vanaf een geluidspad („Aan het soundboard toevoegen” in het menu, als het geluid onder dezelfde
naam in de bibliotheek staat). Tegels verplaats je door ze te slepen, of met Ctrl en de pijltoetsen. Een geluid
waarvan het bestand weg is, wordt gemarkeerd met „Ontbreekt” en kan door een ander worden vervangen.

De uitgang kies je één keer voor het bord: de gebruikelijke uitgang van het systeem, of een kanaal van de console, dat
het geluid via de fader van dat kanaal in de stream brengt. Er wordt niets naar de console geschreven. Het bord wordt
bewaard in `soundboard.json` in de gegevensmap, geschreven naar een tijdelijk bestand en daarna hernoemd. Het heeft
een `version`; alleen een ontbrekend bestand is een leeg bord, een bestand dat niet te lezen is blijft ongemoeid, en
een bestand met een hogere versie dan dit programma schrijft wordt getoond voor zover het leesbaar is en nooit
overschreven, zodat niets verloren gaat wat een nieuwere versie bewaarde.

Een tegel kan worden afgespeeld door:

- een klik of aanraking op de pagina;
- een pad van de console: in de editor van de tegel toont „Afgespeeld door een pad van de console” de
  MIDI-triggerpads, en de keuze is de koppeling onder Instellingen, MIDI-koppelingen, die op het bericht van het pad
  antwoordt (zie Vanaf een pad). De tegel houdt die bij als zijn geluid, volume, manier van werken of de uitgang
  verandert. De tegel raakt die koppeling alleen aan zolang ze precies het geluid is dat de tegel erin zette: doet het
  pad inmiddels iets anders, of is de koppeling in Instellingen verwijderd, dan laat de tegel het pad los en zegt wat
  het pad nu doet. Kies je een pad dat „al ingesteld” is, dan vervangt dat zijn actie, noemt de tegel de actie die
  verdwijnt en biedt hij „Ongedaan” aan. De tegel onthoudt de console van zijn pad, zodat een tweede console nooit
  hetzelfde nummer krijgt; een pad hoort bij één tegel; een tegel met Vasthouden op een pad dat geen loslaten
  verstuurt, zegt dat: het geluid zou tot het einde spelen;
- een globale sneltoets, in de geavanceerde modus: de tegel staat dan onder Instellingen, Sneltoetsen, als „NAME
  afspelen op het soundboard”, met de opdracht die hetzelfde doet. Kies de toetsen opnieuw, zodat het bureaublad erom
  vraagt;
- de opdrachtregel en de lokale API: `openstentor sound play NAME`, `sound.play` met `name`. Een onbekende naam is
  `unknown_sound`, een naam die twee tegels delen is `invalid_params`, een geluid dat weg is is `failed`, en als de
  toepassing niet draait is `sound play` `not_running`, zoals de andere opdrachten die haar nodig hebben. Een tegel
  die speelt zolang hij wordt vastgehouden, speelt op deze manier gevraagd tot het einde. Over het netwerk (WebSocket,
  OSC) bevatten de fouten nooit het pad van een bestand: een geluid dat weg is, wordt alleen met de naam van zijn
  tegel gemeld.

Een geluid dat is gestopt (Esc, een loslaten, `sound.stop`, het verwijderen van de tegel) terwijl zijn bestand nog
werd omgezet, start niet als de omzetting klaar is. Er spelen hooguit 16 geluiden tegelijk. Een geluid start nooit uit
zichzelf bij het openen van de toepassing of na een import: alleen een druk, een pad, een sneltoets of een opdracht
start er een. In demonstratiemodus is niets te horen.

## Bureaublad: meldingen, sneltoetsen en het systeemvak

Deze drie leven in de app, niet in een eigen programma, en ze werken alleen via de opdrachten hierboven, met dezelfde
beveiligingen: er wordt niets naar de console geschreven wat de opdrachtregel niet zou kunnen schrijven.

### Meldingen

Instellingen, Meldingen heeft voor elke melding een schakelaar. Alle staan aan, behalve de laatste.

| Melding | Wanneer | Knop |
|---|---|---|
| Console weg tijdens opname | een console die aan het opnemen was, antwoordt niet meer | |
| Opnameruimte bijna vol | er is minder dan 15 minuten opnameruimte over, eenmaal per opname | |
| Opname beëindigd | een opname eindigt: de lengte wordt genoemd | Kopiëren: opent de pagina Opnames bij de nieuwste opname, de kopie wordt niet gestart |
| Lange kopie of export klaar | het duurde langer dan 20 seconden en het venster staat niet vooraan | |
| Console is terug | de console antwoordt weer nadat ze weg was | |

De regels: zolang een opname loopt, laten alleen de eerste twee zich horen. Over wat je net in het venster hebt gedaan
wordt niets gezegd (een opname die eindigt of een kopie die klaar is terwijl het venster vooraan staat, blijft stil),
en één gebeurtenis geeft één melding. Een console die na een haperinkje alleen opnieuw wordt uitgelezen, is niet
"weg".

Linux en de BSD's gebruiken de dienst van het bureaublad, `org.freedesktop.Notifications`, waarop GNOME, KDE en de
andere bureaubladen antwoorden en die een Flatpak mag aanroepen (het manifest staat dat toe). Windows toont een toast
die PowerShell maakt, onder de naam OpenStentor, en macOS gebruikt `osascript`; beide tonen voorlopig geen knop. Als
het systeem weigert, blijft de melding in het venster.

### Globale sneltoetsen

Instellingen, Sneltoetsen toont wat elke sneltoets doet:

| Actie | Opdrachtregel |
|---|---|
| Opname starten of stoppen | `openstentor record toggle` |
| Marker toevoegen | `openstentor record marker` |
| Alles op mute (noodgeval); een tweede druk zet de kanalen die hij gemute heeft weer aan | `openstentor mute-all toggle` |
| Kanaal 1 tot en met 9 muten of weer aanzetten | `openstentor channel N mute toggle` |
| Pad 1 tot en met 8 van de getoonde bank indrukken | `openstentor pad shown N` |
| Kanaal 1 tot en met 6 beluisteren | `openstentor channel N listen toggle` |

Alles op mute onthoudt per console welke kanalen het mutet. Zolang er daarvan nog gemute zijn, zet de volgende druk
alleen die weer aan en verder niets: een kanaal dat je zelf gemute hebt, blijft gemute, en een kanaal dat je sindsdien
hebt geopend, wordt niet opnieuw gemute. Heb je alle kanalen zelf gemute, dan doet een druk niets. De opdracht heeft
dat geheugen niet: zijn alle kanalen gemute, dan zet `mute-all toggle` ze allemaal weer aan.

In het begin is er geen toets ingesteld, en OpenStentor kiest er nooit een. Waar het bureaublad het
GlobalShortcuts-portaal aanbiedt (GNOME 48 en nieuwer, KDE, onder Wayland en vaak ook onder X11), registreert de knop
"Toetsen kiezen" de sneltoetsen en toont het bureaublad zijn eigen dialoog, waarin je elke toets kiest. Het bureaublad
onthoudt ze, en eenmaal gekozen worden ze bij elke start opnieuw geregistreerd. Een toetsdruk is één actie, ook als
het venster de focus heeft en hem ook hoort: dezelfde actie die binnen 0,4 s twee keer gehoord wordt, wordt één keer
uitgevoerd, en een ingedrukt gehouden toets werkt één keer. Start het portaal opnieuw, dan worden de sneltoetsen
opnieuw geregistreerd; beëindigt het bureaublad ze, dan zeggen het venster en de instellingen dat.

Op Windows, macOS en bureaubladen zonder het portaal stelt OpenStentor zelf nog geen sneltoets in. De pagina zegt dat en
geeft de exacte opdracht van elke actie met een knop Kopiëren: koppel hem in de toetsenbordinstellingen van je systeem.
Bij een Flatpak is de opdracht `flatpak run --command=openstentor io.github.baptgosse.OpenStentor ...`.

### Het pictogram in het systeemvak

Zolang de app op de achtergrond blijft (Instellingen, Op de achtergrond), is het pictogram een rode schijf tijdens een
opname, een oranje als alle kanalen gemute zijn en een grijze als een console weg is; de tooltip zegt het in je eigen
taal. Het menu bevat de toestand, Opname starten of Opname stoppen, Alles op mute of Kanalen weer aanzetten, Marker
toevoegen, OpenStentor tonen en Afsluiten.

GNOME tekent zonder zijn extensie "AppIndicator and KStatusNotifierItem Support" geen pictogram. Wordt er geen gevonden,
dan zegt Instellingen dat, en het sluiten van het venster sluit de app af in plaats van haar te verbergen in een
systeemvak dat nooit verschijnt.

Voor afbeeldingen neemt `OPENSTENTOR_DESKTOP_STATE` in de demomodus woorden aan: `shortcuts-bound` (voorbeeldtoetsen),
`shortcuts-none` (geen portaal), `shortcuts-failed`, `notifications-none`; de toestanden `tray-gnome` en `tray-ok` van
Instellingen komen met `--state`. Een demonstratie stuurt nooit een melding naar het bureaublad en registreert er nooit
een sneltoets.

## Voorkeuren

| Sleutel | Standaard | Betekenis |
|---|---|---|
| `api_socket` | `true` | de lokale socket (en enkele instantie) |
| `bridge_listen` | `"127.0.0.1"` | adres van de WebSocket- en OSC-bruggen |
| `websocket_enabled`, `websocket_port` | `false`, `9171` | WebSocket-brug |
| `websocket_origins` | `[]` | oorsprongen van webpagina’s die naast localhost zijn toegestaan |
| `osc_enabled`, `osc_port`, `osc_feedback` | `false`, `9172`, `""` | OSC-brug |
| `midi_enabled`, `midi_bindings` | `false`, `[]` | MIDI-koppelingen |
| `keep_in_background`, `start_hidden` | `false`, `false` | het venster sluiten laat de app draaien (pictogram in het systeemvak, Linux); openen zonder venster |
| `notify_lost`, `notify_full`, `notify_ended`, `notify_copied`, `notify_back` | `true` voor de eerste vier, `false` | de vijf meldingen |
| `shortcuts_chosen` | `false` | de globale sneltoetsen zijn eenmaal gekozen: het portaal wordt er bij elke start naar gevraagd |
| `physical_level`, `restore`, `board_import`, `unused_files` | `false` | gedrag dat nog wordt getest, zie hieronder |

De pagina Instellingen van de app bewerkt dit alles, past het meteen toe (zonder herstart),
toont het token op verzoek, kopieert of vervangt het, en heeft een editor voor de MIDI-koppelingen met
een knop "Leren" die de trigger uit een druk op een pad afleest. `physical_level` (standaard `false`) schakelt
het gedrag in dat nog wordt getest en het niveau van fysieke kanalen instelt; het bleek op een echte console
het geluid af te kappen, dus laat het uit, tenzij je helpt het te testen. `restore` laat een opgeslagen show
terugschrijven, `board_import` laat een boardbestand pads vervangen en `unused_files` laat geluiden
van de console verwijderen. Alle drie zijn alleen op een gesimuleerde console geprobeerd: sla je show op
de console zelf op voordat je er een inschakelt.

Een brug die niet kan starten (poort bezet, ongeldig adres) wordt in de terminal gemeld en de
app blijft draaien.

## Beveiliging

- De socket wordt in je runtime-map aangemaakt met modus 0600, en de gebruikers-id van elk
  verbindend proces wordt gecontroleerd, dus alleen je eigen programma’s kunnen hem gebruiken. Elk programma dat als
  jij draait, kan dus de console bedienen: dat is het doel van de interface.
- Verouderde sockets na een crash worden vervangen; een socket die antwoordt, wordt nooit vervangen.
- De netwerkbruggen staan **standaard uit** en zijn aan localhost gebonden. Als je `bridge_listen` op een
  ander adres zet, heeft de WebSocket nog steeds zijn token nodig en heeft OSC helemaal geen authenticatie:
  iedereen die de UDP-poort kan bereiken, kan op je pads drukken. Houd OSC op een vertrouwd netwerk.
- Shell-opdrachten komen alleen uit de koppelingen in je eigen voorkeurenbestand. Geen enkele methode van enige
  interface, lokaal of via het netwerk, kan er een aanmaken, wijzigen of uitvoeren.
- Ontwikkelaarstoegang (`raw.*`) vraagt de lokale socket en een uitdrukkelijk `unsafe: true` (`--unsafe`).
  Inloggegevens (wifi, accounts) maken nooit deel uit van de gewone antwoorden; een opgeslagen show laat ze weg,
  tenzij je om `include_credentials` vraagt.
- Verzoeken zijn in grootte beperkt en trage clients worden losgekoppeld; er is geen snelheidslimiet, dus geef
  het token niet aan een programma dat je niet vertrouwt.
- Het dock voor OBS staat standaard uit en luistert alleen op `127.0.0.1`. Het adres bevat een eigen geheim, los van het API-token en van de gekoppelde telefoons: de pagina en haar WebSocket weigeren een ontbrekend of fout geheim (401), een andere `Host` dan `127.0.0.1:<poort>` of `localhost:<poort>` en een andere `Origin` dan hun eigen (403), en bereiken alleen de methoden en onderwerpen die hierboven onder OBS staan. Wie het adres heeft, kan vanaf deze computer je pads en de knoppen van het dock indrukken. Deel het dus niet. „Nieuw adres” vervangt het en verbreekt de geopende docks.
