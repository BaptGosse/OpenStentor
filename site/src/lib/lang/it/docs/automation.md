# Automazione e controllo remoto

Ogni comando della console si può automatizzare con uno script, e più programmi possono usarlo contemporaneamente.
Solo un processo parla con la console: l’applicazione. Finché è in esecuzione, la riga di comando e tutti gli
altri programmi passano dal suo **socket locale**; quando non è in esecuzione, la riga di comando apre la
console da sola. Gli stessi comandi sono disponibili, se li attivi, via **WebSocket** e
**OSC**, e i trigger **MIDI** dei pad della console possono avviarne uno qualsiasi.

- Versione dell’interfaccia: **1** (`api.version`). Cambia solo quando qualcosa viene rimosso o
  cambia significato; nuovi metodi e nuovi campi possono comparire in qualsiasi momento, quindi i client devono ignorare
  i campi che non conoscono.
- I comandi usano nomi comprensibili: un canale è un numero da 1 a 9 o un nome, un pad è un banco e un
  pad contati da 1. Non servono mai i percorsi grezzi nell’albero di stato della console.

## Riga di comando

```
openstentor                              # apre l’applicazione (un secondo avvio mostra la prima finestra)
openstentor info | channels | pads | recordings
openstentor channel 3 mute [on|off|toggle]      # canale 3, oppure V1, V2, "Combo 1", oppure il nome che gli hai dato
openstentor channel Alice mute                  # un canale che hai chiamato Alice nella pagina Canali
openstentor channel 3 unmute
openstentor channel 2 listen [on|off|toggle]    # solo canali fisici
openstentor channel V2 level 80%                # solo fader virtuali (da 7 a 9); va bene anche 0.8
openstentor mute-all [on|off|toggle]            # tutti i canali insieme, per le emergenze
openstentor pad press BANK PAD
openstentor pad shown PAD                       # un pad del banco che la console mostra ora
openstentor pad save BANK PAD [--cut] [--output DIR]   # salva il suono di un pad su questo computer
openstentor sound play NAME                     # un riquadro del soundboard di questo computer, senza badare alle maiuscole
openstentor sound stop [NAME]                   # un riquadro, o tutti i suoni di questo computer
openstentor sound list                          # i riquadri, pagina per pagina
openstentor bank select N | next | previous
openstentor record start|pause|resume|stop|toggle|marker|status
openstentor show list | save [--include-credentials] [--output DIR]   # (anche: save-show)
openstentor param list | get NAME | set NAME VALUE
openstentor watch [--topic T]... [--channel C]... [--meters [HZ]]
openstentor midi devices | monitor | note CHANNEL NOTE [--velocity V] [--duration MS]
openstentor consoles                                    # tutte le console, con i nomi che --console accetta
openstentor raise
openstentor raw get|set PATH NAME [VALUE] --unsafe     # solo per sviluppatori
openstentor raw watch                                   # ogni modifica di una proprietà (la console a sé stessa)
openstentor realign                                     # dice quali livelli non sono quello del fader
openstentor completions bash|zsh|fish|elvish|powershell
openstentor man                                         # pagina di manuale sullo standard output
```

`--console NAME|KEY` sceglie una console quando ce ne sono più di una collegata, vedi [Più
console](#several-consoles). `--json` stampa il risultato di qualsiasi comando in JSON, `--demo` usa la console simulata (`--demo duo` il RØDECaster Duo simulato, `--demo pro-ii` oppure `--demo` da solo il Pro II) (e il
socket demo dell’applicazione, se è in esecuzione un’applicazione demo). Ripeti `--demo` per simulare più
console insieme: `--demo pro-ii --demo duo`. Codici di uscita: 0 riuscito, 1 fallito, 2 uso
errato. `--page PAGE`, `--screenshot FILE` e `--theme light|dark|system` valgono ancora per l’applicazione
senza comando. `--demo` e `--screenshot` usano il tema chiaro se non indichi `--theme`, qualunque sia il computer.

Per installare i completamenti e la pagina di manuale, per esempio:

```
openstentor completions bash > ~/.local/share/bash-completion/completions/openstentor
openstentor man > ~/.local/share/man/man1/openstentor.1
```

`set PATH NAME VALUE` ora è `raw set PATH NAME VALUE --unsafe`, e il vecchio output di `watch` è
`raw watch`; `watch` stampa gli eventi comprensibili qui sotto.

## Socket locale

`$XDG_RUNTIME_DIR/openstentor.sock` (`openstentor-demo.sock` per `--demo`, `openstentor-demo-duo.sock` per `--demo duo`, i nomi uniti per più console; `OPENSTENTOR_SOCKET`
sostituisce il percorso). JSON-RPC 2.0, un messaggio JSON per riga, UTF-8. Le righe sono limitate a 64 KiB.
Un client che legge troppo lentamente (256 messaggi indietro) o invia una riga troppo grande viene disconnesso.
Le richieste senza `id` sono notifiche e non ricevono risposta.

```
-> {"jsonrpc":"2.0","id":1,"method":"channel.mute","params":{"channel":3,"muted":true}}
<- {"jsonrpc":"2.0","id":1,"result":{"ok":true}}
-> {"jsonrpc":"2.0","id":2,"method":"channel.mute","params":{"channel":42,"muted":true}}
<- {"jsonrpc":"2.0","id":2,"error":{"code":-32001,"message":"channel 42 does not exist; channels are numbered 1 to 9","data":{"code":"unknown_channel"}}}
```

Le scritture vengono messe in coda per la console e ricevono risposta subito; leggi lo stato (oppure iscriviti agli eventi)
per vederne l’effetto, che la console conferma qualche millisecondo dopo. Le richieste in batch non sono
supportate.

### Metodi

| Metodo | Parametri | Risultato |
|---|---|---|
| `api.version` | nessuno | `{api_version, app, app_version}`; sul socket locale anche `program`, la copia che risponde, e `folder`, dove tiene i suoi file |
| `consoles.list` | nessuno | `[{number, name, model, state, shown}]`, con `key` sul socket locale |
| `state.get` | nessuno | connessione, console, `channels[]`, banco di pad attuale, registratore |
| `channels.list` | nessuno | `[{channel, label, name, title?, virtual, muted, listening, level}]`; `title` è il nome dato al canale, assente quando non ce n’è uno |
| `channel.mute` | `channel`, `muted` | `{ok}` |
| `channel.listen` | `channel`, `on` (canali fisici) | `{ok}` |
| `channel.level` | `channel`, `level` da 0 a 1 (solo fader virtuali) | `{ok}` |
| `pads.list` | nessuno | `[{bank, pad, kind, name, active, file}]` |
| `pad.press` | `bank` da 1 a 8, `pad` da 1 a 8 | `{ok}` |
| `pad.save` | `bank`, `pad`, `cut` (false), `output` (solo socket locale) | `{folder, files[], skipped[]}`; percorsi solo sul socket locale |
| `bank.select` / `bank.step` | `bank` / `step` (+1, -1) | `{ok}` |
| `recorder.get` | nessuno | `{state, elapsed_ms, destination, remaining_s}` |
| `recorder.start` `pause` `resume` `stop` `marker` | nessuno | `{ok}` |
| `recordings.list` | nessuno | volumi di memoria, registratore, registrazioni |
| `shows.list` | nessuno | `[{name, exported_at, firmware, credentials_removed, file, path}]` |
| `show.save` | `include_credentials` (false), `output` (solo socket locale) | `{file, path}` |
| `param.list` / `param.get` / `param.set` | `name` [, `value`] | vedi sotto |
| `midi.note` | `channel` da 1 a 16, `note`, `velocity` (100), `duration_ms` (100, max 5000) | `{ok}` |
| `app.show` | nessuno | `{ok}`, porta la finestra in primo piano |
| `sounds.list` | nessuno | `{output, pages: [{page, name, tiles: [{name, mode, volume, playing, gone, file}]}]}`; `file` solo sul socket locale |
| `sound.play` | `name` | `{ok}`: preme il riquadro del soundboard chiamato `name`; non serve alcuna console |
| `sound.stop` | `name` (senza, tutti i suoni) | `{ok, stopped}` |
| `events.subscribe` / `events.unsubscribe` | vedi Eventi | `{subscribed}` |
| `raw.get` / `raw.set` | `path`, `name` [, `value`], `unsafe: true` | solo socket locale |

`channel` è un numero (`3`) oppure un nome: l’etichetta (`"V1"`), il nome dato al canale nella pagina Canali
(`"Alice"`) o ciò che il canale riproduce (`"Combo 1"`); maiuscole e minuscole non contano. Un numero indica sempre la
posizione, anche quando a un canale è stato dato quel numero come nome. Si guarda prima l’etichetta; se non
corrisponde a nulla, il nome dato a un canale e ciò che un canale riproduce contano insieme: un nome dato a un canale
e riprodotto da un altro dà quindi `ambiguous_channel`, come ogni nome che corrisponde a più canali. I nomi dati ai
canali restano sul computer: non vengono mai scritti sulla console, e la console interrogata decide quali nomi
contano (`--console`).

Un **livello** si può impostare solo sui fader virtuali. Il livello di un canale fisico segue il suo fader
hardware; scriverlo da un programma ha interrotto l’audio su una console vera, quindi viene rifiutato.
Anche `raw.set` rifiuta `mixLevelWithAnchor`.

Una scrittura grezza di `channelInputSource` viene controllata come la pagina Canali controlla la scelta di una
sorgente. Senza `unsafe: true` (`--unsafe`), l’errore dice perché quando la sorgente sarebbe su due canali insieme o
si sentirebbe appena arriva (fader alzato, canale in ascolto, un livello proprio in un mix, o un fader di cui la
console non dice la posizione). Con l’opzione, la scrittura passa così com’è: l’accesso grezzo non toglie mai una
sorgente da un altro canale.

`recorder.start` richiede un registratore fermo, `pause` uno in registrazione, `resume` uno in pausa, `stop`
e `marker` uno in funzione; qualsiasi altro caso dà `wrong_state` (non è un interruttore che fa il contrario
di ciò che intendevi). I comandi del registratore premono il pulsante di registrazione come fa la console;
il loro effetto su una console vera non è ancora stato verificato.

### OBS, la trasmissione, la rete e i mix

Questi metodi riguardano l’applicazione, non una console: non prendono `console`, rispondono allo stesso modo con due console e la riga di comando risponde `not_running` quando l’applicazione non è in esecuzione. `obs.scene`, `obs.transition` e `obs.studio` interrogano OBS tramite il suo server WebSocket, con l’indirizzo e la password di OBS, Scene e pad; `obs.state` e l’argomento `obs` dicono cosa l’applicazione sa di OBS finché «Comanda OBS» è attivo. `streaming.state`, `streaming.start` e `streaming.stop` comandano le destinazioni radio di Trasmissione, Radio come i suoi tasti. `lan.state`, `lan.share` e `lan.output` sono gli interruttori di Trasmissione, Rete locale, con gli stessi controlli. `mixes.list`, `mix.strip`, `mix.create`, `mix.channels`, `mix.effect` e `mix.offer` leggono e cambiano i mix di Trasmissione, Mix, che sono i canali virtuali della pagina Computer; non scrivono mai nella console e nessuno elimina un mix. Gli esempi completi sono nella [pagina in inglese](https://github.com/BaptGosse/OpenStentor/blob/main/docs/automation.md).

### Composizioni

Una composizione è un elenco con nome di passi che una sola pressione esegue. `compositions.list` le elenca, `composition.run` prende `id` o `name`, `composition.stop` termina quella in corso dopo il passo attuale e `composition.answer` risponde alla domanda di un passo «Chiedi prima di continuare». L’argomento `compositions` invia gli stati `started`, `step`, `waiting`, `failed`, `done`, `stopped` e `declined`. Riga di comando: `openstentor composition list`, `composition run Pausa`, `composition stop`.

### Più console

Ogni metodo che riguarda una console accetta `console`, oltre ai propri parametri: il nome mostrato
dall’applicazione (senza distinzione tra maiuscole e minuscole), il numero di `consoles.list`, i primi caratteri (almeno 4)
della chiave, oppure una parola del nome che nessun’altra console ha (`duo`). `param.set` con `"console": "studio"` vale per quella console, qualunque cosa mostri la finestra.

Senza `console`, un comando va alla console mostrata dalla finestra principale. Con due console collegate,
ciò che non si può annullare (i `recorder.*` che scrivono, `param.set`, `raw.set`, `realign`) viene rifiutato
con `ambiguous_console` e l’elenco dei nomi. Un nome che nessuno ha dà `unknown_console`.

Gli eventi portano `console`, il nome della console da cui provengono. `events.subscribe` segue la console
mostrata: dopo un cambio, viene inviato il suo stato completo. Con `"console": "studio"` segue quella console,
con `"console": "*"` le segue tutte.

### Parametri con nome

`param.get` e `param.set` danno nomi stabili ai valori utili. `param.list` li elenca:

| Nome | Tipo | Scrivibile |
|---|---|---|
| `console.device`, `console.firmware`, `console.show`, `connection.state` | testo | no |
| `recorder.state`, `recorder.elapsed_ms` | testo, intero | no |
| `pads.bank` | intero da 1 a 8 | sì |
| `channel.<n>.label` | testo | no |
| `channel.<n>.mute`, `channel.<n>.listen` | booleano | sì |
| `channel.<n>.level` | numero da 0 a 1 | sì, fader virtuali |
| `pad.<bank>.<pad>.name`, `pad.<bank>.<pad>.active` | testo, booleano | no |

`<n>` è un numero o un nome senza punti. I booleani accettano `true`/`false`, `on`/`off`, `1`/`0`.

### Eventi

`events.subscribe` con `topics` (vuoto: tutto tranne gli indicatori di livello), `channels` (vuoto: tutti) e
`meters_hz` (da 1 a 30, predefinito 10) trasforma la connessione in un flusso di eventi. Gli eventi sono
notifiche `{"jsonrpc":"2.0","method":"event","params":{"topic":...}}`:

| Argomento | Campi | Quando |
|---|---|---|
| `connection` | `state`, `detail` | cambia il collegamento con la console: `searching`, `connecting`, `resyncing`, `connected`, `demo`, `no_access`, `busy`, `protection_needed`, `unsupported`, `failed` |
| `channel` | l’intero canale come in `channels.list` | mute, listen, livello (variazioni sopra lo 0,4 %) o nome |
| `pad` | `bank`, `pad`, `name`, `active` | un pad parte o si ferma, oppure viene rinominato |
| `bank` | `bank` | cambia il banco mostrato sulla console |
| `recorder` | come `recorder.get` | cambio di stato, e ogni secondo durante la registrazione |
| `meters` | `channels[9]` e `main`, ciascuno `{peak_db, rms_db, clip}` | solo se richiesto, al massimo `meters_hz` volte al secondo |

Gli indicatori di livello vengono dalla cattura audio della console fatta dall’applicazione; `watch` senza
l’applicazione non può mostrarli.

### Codici di errore

La stringa `error.data.code` e il numero JSON-RPC non cambiano mai:

`parse_error` -32700, `invalid_request` -32600, `method_not_found` -32601, `invalid_params`
-32602, `internal` -32603, `not_connected` -32000, `unknown_channel` -32001, `ambiguous_channel`
-32002, `unknown_pad` -32003, `unknown_parameter` -32004, `read_only` -32005, `not_allowed`
-32006, `wrong_state` -32007, `timeout` -32008, `too_large` -32009, `unsupported` -32010,
`failed` -32011, `not_running` -32012, `unknown_console` -32013, `ambiguous_console` -32014,
`unknown_sound` -32015.

## Esempi

### Shell

```bash
sock="$XDG_RUNTIME_DIR/openstentor.sock"
echo '{"jsonrpc":"2.0","id":1,"method":"channels.list"}' | socat - UNIX-CONNECT:"$sock" | jq '.result[] | select(.muted)'

openstentor channel 3 mute toggle
openstentor --json record status | jq -r .state
openstentor watch --topic recorder | while read -r line; do notify-send "OpenStentor" "$line"; done
```

### Python (solo libreria standard)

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
while True:                       # gli eventi arrivano come notifiche
    message = json.loads(oc.file.readline())
    print(message["params"])
```

### OBS

L’applicazione serve da sé un dock per OBS. Nella pagina OBS attiva **Dock in OBS** e premi «Copia», poi in OBS apri il menu Dock, Dock browser personalizzati, dai un nome al dock, incolla l’indirizzo e fai clic su Applica. Il dock mostra, dall’alto in basso, una riga di stato; le scene, quella in onda segnata e, in modalità studio, l’anteprima segnata con un tasto Take (una frase le sostituisce quando «Controlla OBS» è disattivato o OBS non è connesso); i pad della banca con colori e nomi, e la banca precedente e successiva; il registratore della console (tempo, avvio, stop, marcatore); e un tasto di muto per ogni canale. È scuro come OBS, chiaro quando lo chiede il sistema, si riconnette da solo e rilascia un pad tenuto premuto quando OBS perde il focus.

Su Linux OBS ha questi dock solo con X11. Con Wayland il menu manca: incolla l’indirizzo in una finestra del browser e tienila accanto a OBS, la pagina è la stessa. Avviato con `QT_QPA_PLATFORM=xcb`, OBS usa X11, ma l’OBS di Fedora 44 (32.1.1) allora si chiude all’avvio appena ha un dock del browser. Il dock è stato provato nell’OBS 32.2.0 dei suoi autori su Ubuntu, con la console simulata.

Il dock è una pagina a sé, disattivata in modo predefinito (`obs_dock_enabled`). Ascolta solo su `127.0.0.1`, qualunque cosa dica `bridge_listen`, sulla porta 9176 (`obs_dock_port`, visibile in modalità avanzata). Il suo indirizzo è `http://127.0.0.1:9176/dock?key=<segreto>`. Il segreto è suo e basta, conservato in `obs-dock-key` nella cartella di configurazione (leggibile solo da te); non è il token dell’API né un telefono associato, e non compare in alcun registro, rapporto o risposta. La pagina e il suo WebSocket (`/dock/ws`) rispondono 401 senza di esso. «Nuovo indirizzo» crea un nuovo segreto e interrompe subito i dock aperti, e anche disattivare il dock li interrompe. Il dock può chiamare `state.get`, `channels.list`, `pads.list`, `recorder.get`, `channel.mute`, `pad.press`, `pad.hold`, `bank.select`, `bank.step`, `recorder.start`, `recorder.stop`, `recorder.marker`, `obs.state`, `obs.scene`, `obs.transition` e `obs.studio`, e iscriversi agli argomenti `connection`, `channel`, `pad`, `bank`, `recorder` e `obs`; tutto il resto è `not_allowed`.

Per un dock tuo, carica una tua pagina nello stesso menu, servita per esempio da `python3 -m http.server --bind 127.0.0.1` (l’origine della pagina deve essere `localhost`, `127.0.0.1` oppure essere elencata nelle preferenze). Attiva prima il WebSocket e copia il token da `~/.config/openstentor/api-token`:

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

Per avviare il registratore della console con OBS, usa uno script Python di OBS (Tools, Scripts):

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

- Il modo più semplice: l’azione **System, Open** con `openstentor channel 3 mute toggle`, oppure
  `openstentor pad press 1 4`. Ogni pressione avvia un breve comando che parla con l’applicazione
  in esecuzione.
- Con un riscontro visivo (un tasto che mostra lo stato del mute): Bitfocus Companion con una connessione generica OSC o
  WebSocket, usando gli indirizzi e i messaggi qui sotto.

### Stream Deck e superfici di controllo (Companion)

`integrations/companion/` contiene un modulo per [Bitfocus Companion](https://bitfocus.io/companion), che trasforma uno Stream Deck (e altre superfici) in una superficie di controllo della console. Parla con il WebSocket dell’applicazione (Impostazioni, Controllo remoto; porta 9171 e token di `~/.config/openstentor/api-token`). Azioni: mute, fader virtuali, pad, banchi, registratore, soundboard, OBS, trasmissione, condivisione in rete e canali di un mix. Ci sono anche riscontri, variabili e preset; ciò che l’API non offre non può essere un tasto. Dettagli: `integrations/companion/README.md`.

## WebSocket

Disattivato in modo predefinito. Attivalo nelle preferenze (`websocket_enabled`); resta in ascolto su
`bridge_listen` (predefinito `127.0.0.1`) e `websocket_port` (predefinita 9171).

- JSON-RPC su frame di testo, stessi metodi e stessi eventi del socket; un messaggio per frame, al massimo 64 KiB.
- Il **token è obbligatorio**: `ws://127.0.0.1:9171/?token=...` oppure `Authorization: Bearer ...`. Viene
  creato una volta sola, leggibile solo da te, in `~/.config/openstentor/api-token`; cancella il file e
  riavvia per cambiarlo.
- Una richiesta con un’intestazione `Origin` (una pagina web) viene rifiutata, a meno che l’host sia `localhost`,
  `127.0.0.1` o `[::1]`, oppure l’origine sia in `websocket_origins`.
- Non disponibili dalla rete: `raw.*`, `show.save` con `output`, i percorsi dei file nelle risposte.

## Telecomando da telefono

Una pagina servita dall’applicazione per un telefono o un tablet della stessa rete, senza nulla da installare. È disattivata per impostazione predefinita: attiva «Controllo remoto da telefono o tablet» in Impostazioni, Controllo remoto; la pagina si trova allora a `http://<indirizzo di questo computer>:9173/remote`. L’associazione chiede il codice di 6 cifre mostrato nelle Impostazioni (valido una volta, 10 minuti, 5 tentativi) e dà un token di 256 bit che il telefono conserva; il computer conserva solo l’impronta, per al massimo 16 dispositivi, e «Dimentica i dispositivi associati» li cancella. Un token associato può chiamare solo un elenco chiuso di metodi (stato, canali, pad, registratore, trasmissione). Il traffico è HTTP semplice: usa una rete di cui ti fidi.

## Condividere l’audio sulla rete locale

Il mix della console può essere servito sulla rete locale come flusso HTTP, RTP o VBAN: Trasmissione, Rete locale, e i metodi `lan.state`, `lan.share` e `lan.output` qui sopra. Vedi [local-network.md](https://github.com/BaptGosse/OpenStentor/blob/main/docs/local-network.md).

## OSC

Disattivato in modo predefinito (`osc_enabled`), UDP su `bridge_listen` e `osc_port` (predefinita 9172). Indirizzi:

| Indirizzo | Argomenti | Effetto |
|---|---|---|
| `/openstentor/channel/<n>/mute` | 1 o 0 (`i`, `T`, `F`) | mute, unmute |
| `/openstentor/channel/<n>/listen` | 1 o 0 | listen attivo o disattivo |
| `/openstentor/channel/<n>/level` | decimale da 0 a 1 | livello del fader virtuale |
| `/openstentor/pad/<bank>/<pad>` | nessuno, oppure diverso da zero | preme un pad (un rilascio con 0 viene ignorato) |
| `/openstentor/bank` | intero da 1 a 8 | seleziona il banco |
| `/openstentor/bank/next`, `/openstentor/bank/previous` | nessuno | passo |
| `/openstentor/recorder/start`, `pause`, `resume`, `stop`, `marker` | nessuno | registratore |
| `/openstentor/show/save` | nessuno | salva lo show |
| `/openstentor/sync` | nessuno | rimanda ogni valore a chi ha scritto |
| `/openstentor/console/<name>/…` | come sopra | gli stessi indirizzi per una console precisa, come `/openstentor/console/studio/channel/1/mute` |

`<name>` è il nome della console in minuscolo con `-` tra le parole, il suo numero, oppure l’inizio della sua
chiave. Gli indirizzi senza di esso valgono per la console mostrata, tranne il registratore, che lo
richiede quando sono collegate più console.

Il riscontro va a `osc_feedback` (`host:port`) oppure, se è vuoto, a tutti i mittenti dell’ultimo minuto
(al massimo 8): `/openstentor/channel/<n>/mute|listen` (`i`), `/level` (`f`),
`/openstentor/pad/<bank>/<pad>/active` (`i`), `/openstentor/bank` (`i`),
`/openstentor/recorder/state` (`s`) e `/elapsed` (`i`, ms), `/openstentor/connection` (`s`).
Un comando rifiutato riceve come risposta `/openstentor/error` e un testo. I bundle sono accettati.

## MIDI

La console è un dispositivo MIDI USB conforme alla classe («RODECaster Pro II MIDI 1»). OpenStentor usa
direttamente il file di dispositivo MIDI grezzo di ALSA `/dev/snd/midiC<card>D0`, trovato tramite
`/proc/asound/cards`: nessuna libreria, nessun header di ALSA in fase di compilazione, nessun `unsafe`, nulla da installare,
e ritrova la console dopo che è stata scollegata. (Era stato considerato un collegamento al crate `midir`: per compilarlo servono gli
header di sviluppo di ALSA e `pkg-config`.) Il file di dispositivo deve essere leggibile da te, cosa che avviene in una sessione
desktop; la porta può essere usata da un solo programma alla volta, quindi `openstentor midi monitor` e i collegamenti (binding)
si escludono a vicenda.

`openstentor midi monitor` stampa ciò che la console invia: imposta il trigger MIDI di un pad sulla console
(o nella pagina Pads) in modo che invii una nota, premilo e leggi il canale e il numero. Poi aggiungi i binding
a `~/.config/openstentor/preferences.json`:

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

Un trigger è `note_on`, `note_off`, `control_change` o `program_change` con il `number`, e
facoltativamente il `channel` (da 1 a 16) e il `value` (velocity o valore del controller). `api` esegue qualsiasi
comando di questo documento. `shell` avvia `program` con `args` **senza una shell** (quindi niente
virgolette da gestire, niente `&&`, niente pipe: scrivi uno script e richiamalo), con il messaggio in
`OPENSTENTOR_MIDI_KIND`, `_CHANNEL`, `_NUMBER` e `_VALUE`; al massimo 8 programmi in esecuzione contemporaneamente.
Con più console, un binding agisce sulla console da cui è arrivato il suo messaggio; `console`, un nome o una
chiave accanto a `trigger`, lo manda a un’altra, e `source`, la chiave intera di una console, lo fa rispondere solo a
quella console. I programmi `shell` ricevono il nome in
`OPENSTENTOR_CONSOLE`. `midi.note` invia note alla console, che fa
qualcosa solo se è impostata per reagire all’ingresso MIDI. Un binding che preme un pad o invia una nota non riparte
entro 0,4 secondi, così la risposta della console non lo riavvia senza fine.

### Fare qualcosa su questo computer

Tre altre azioni agiscono sul computer e non sulla console. Le scrive la pagina Pad (più avanti) e si possono scrivere
a mano:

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

- `sound` riproduce un file con il programma che riproduce le anteprime della libreria (`pw-play` su Linux, `afplay` su
  macOS, OpenStentor stesso su Windows). `output` è il nome di un nodo del sistema audio, come lo dà `pw-dump`, e in sua
  assenza è l’uscita abituale: solo Linux. `volume` va da 0 a 100 (100 in sua assenza), solo Linux e macOS. `mode` è
  `toggle` (il valore predefinito: una pressione lo avvia, la successiva lo ferma), `one_shot` (ogni pressione lo
  riproduce dall’inizio fino alla fine) o `hold` (suona finché il pad è tenuto premuto: il pad deve inviare anche il
  rilascio, cosa che una nota fa con un note off e un controller con qualsiasi valore diverso da quello della pressione,
  o con 0 quando il trigger non ha un `value`; si ferma anche quando la console scompare). Più suoni suonano insieme, sedici al
  massimo. Un file che il lettore non sa leggere (un MP3, per esempio) viene convertito una volta con `ffmpeg` e la
  copia resta nella cartella della cache.
- `keys` preme una scorciatoia: i modificatori `Ctrl`, `Alt`, `Shift` e `Super`, poi un solo tasto, come `F5`, `Space`,
  `Page Down` o una lettera. Il desktop deve consentirlo, vedi sotto.
- `stop_sounds` ferma ogni suono avviato dalle associazioni. La stessa azione è nell’elenco dell’editor di
  Impostazioni, Associazioni MIDI, come “Ferma tutti i suoni di questo computer”.

Il suono esce dal computer, non dalla console. Per portarlo nello stream, dai a `output` il nodo di un canale della
console (la pagina Computer li elenca): raggiunge allora il mix attraverso il fader che porta quel canale.

Su Linux la pressione dei tasti passa dal portale RemoteDesktop (`org.freedesktop.portal.RemoteDesktop`), che GNOME e
KDE offrono: OpenStentor chiede solo la tastiera, con `persist_mode` 2 (finché non viene revocato), e conserva il token
di ripristino in `keyboard-token` nella cartella dello stato, così il desktop chiede una sola volta. Poi invia i
simboli dei tasti con `NotifyKeyboardKeysym`, prima i modificatori e rilasciati per ultimi. Non viene premuto nulla
prima che la persona abbia scelto “Consenti di premere i tasti” nell’editor del pad. Se il permesso è stato ritirato,
il desktop può chiederlo una volta a una pressione; se viene rifiutato, o nessuno risponde entro 20 secondi, il token
viene dimenticato e il pad propone di nuovo “Consenti di premere i tasti”. Una scorciatoia che non si può premere entro
un secondo viene scartata, così non finisce in un’altra finestra. Solo tu puoi leggere il token. Su Windows e macOS, e su un desktop senza quel portale, `keys` non fa nulla e la pagina
Pad lo dice.

Nulla di tutto questo funziona se OpenStentor non è in esecuzione: le associazioni sono eseguite dall’applicazione, che
deve essere in esecuzione, in background quando la finestra è chiusa (Impostazioni, In background, “Resta in
esecuzione in background”).

### Da un pad

Nell’editor di un pad con trigger MIDI, “Su questo computer” sceglie che cosa fa il pad qui: niente, riprodurre un
suono, premere una scorciatoia da tastiera, eseguire un comando o un’azione di OpenStentor. La scelta è
un’associazione di questo stesso elenco: l’editor trova l’associazione il cui trigger risponde al messaggio del pad (il
canale e il numero della nota o del controller del pad; per un pad che non ha un messaggio proprio, il controller da 0
a 63 sul canale 1, numerato come il pad) e la crea, la modifica o la rimuove. Compare in Impostazioni, Associazioni
MIDI, dove si può rinominare o eliminare, e un suono o una scorciatoia vi è conservato così com’è. L’associazione porta
la chiave della console in `source`. Negli argomenti di un comando, quello che contiene spazi sta tra virgolette dritte.

Scegliere qualcosa non attiva mai “Esegui le associazioni”: finché è disattivato, il pad dice che non fa nulla e quante
altre associazioni verrebbero eseguite, con un tasto per attivarlo. Una scelta incompleta lascia quello che il pad
faceva, e la pagina dice che cos’è. “Niente” rimuove l’associazione, e la pagina permette di annullare. È elencata anche
ogni altra associazione che una pressione o un rilascio del pad esegue: quella che riguarda solo questo pad si può
rimuovere lì; quella per qualsiasi canale, qualsiasi valore di un controller o, con più console, qualsiasi console si
modifica solo nelle Impostazioni.

Quando due pad inviano lo stesso messaggio, o un pad quello del tasto di registrazione (controller 17 sul canale 1, 1 poi
0), l’editor lo dice e propone il numero più basso che nient’altro invia.
Usarlo scrive `padTriggerCustom` e `padTriggerControl` di quel pad con la stessa scrittura delle righe “Messaggio
proprio” e “Controller”. L’associazione di un pad segue il suo messaggio quando cambia nell’editor, a meno che un altro
pad invii il vecchio o il nuovo, o che il nuovo abbia già un’associazione: allora resta sul vecchio messaggio, e la
pagina lo dice con un tasto per rimuoverla.

### Scene di OBS da un pad

Un pad può cambiare la scena di OBS Studio, oppure avviare e fermare la sua registrazione o la sua diretta. OpenStentor parla con il server WebSocket di OBS 28 e successivi (Strumenti, Impostazioni server WebSocket; porta 4455). Nell’editor di un pad, «Comanda OBS» offre «Cambia la scena di OBS» e l’avvio o l’arresto di registrazione e diretta; i collegamenti sono `obs_scene`, `obs_recording` e `obs_streaming`. La password è conservata in OBS, Scene e pad, in un file che solo tu puoi leggere, e non finisce mai in un registro. Un problema viene detto una volta sola e tutto funziona solo finché OpenStentor è in esecuzione.

### Condurre una trasmissione con OBS

La scheda Scene e pad della pagina OBS fa della console un piccolo mixer video: «Comanda OBS» tiene una connessione che segue scene, modalità studio, registrazione, diretta e ingressi audio. I pad video della console possono comandare OBS, e un banco di pad può fare da selettore di scene (collegamenti `obs_switch` e `obs_take`, transizione a taglio o dissolvenza). Il tally accende i pad di rosso per la scena in onda e di verde per l’anteprima. Altre azioni: `obs_source`, `obs_mute`, `obs_replay`, `obs_screenshot`, `obs_virtual_cam`; un fader virtuale può seguire il volume di un ingresso da -100 a +26 dB. Ogni richiesta è nella [pagina in inglese](https://github.com/BaptGosse/OpenStentor/blob/main/docs/automation.md).

## Il soundboard di questo computer

La pagina Pad ha due lati, «Sulla console» e «Su questo computer». Il secondo è una tavola di riquadri che riproducono
suoni della libreria su questo computer: tutti i riquadri che vuoi, in pagine a cui dai un nome. Un riquadro ha un
nome, un colore, un suono, un volume e un modo di agire: Alterna (una pressione avvia, un’altra ferma), Una volta
(ogni pressione lo riproduce dall’inizio) o Tieni (suona finché lo tieni premuto). Un riquadro che suona mostra a che
punto è e si ferma quando lo premi di nuovo; Esc, il tasto «Ferma tutti i suoni» e la scorciatoia globale con lo
stesso nome fermano tutto. I file si aggiungono trascinandoli sulla tavola, dalla libreria o da un pad sonoro
(«Aggiungi al soundboard» nel suo menu, quando il suono è nella libreria con lo stesso nome). I riquadri si spostano
trascinandoli, o con Ctrl e le frecce. Un suono il cui file non c’è più è segnato «Mancante» e se ne può dare un
altro.

L’uscita si sceglie una volta per la tavola: l’uscita abituale del sistema, oppure un canale della console, che porta
il suono nello stream attraverso il fader di quel canale. Sulla console non si scrive nulla. La tavola è conservata in
`soundboard.json` nella cartella dei dati, scritto in un file temporaneo e poi rinominato. Porta una `version`; solo
un file assente è una tavola vuota, un file che non si legge resta com’è, e un file con una versione più alta di
quella che questo programma scrive viene mostrato per quanto si legge e mai riscritto, così che nulla di ciò che una
versione più recente ha conservato vada perso.

Un riquadro può essere riprodotto da:

- un clic o un tocco sulla pagina;
- un pad della console: nell’editor del riquadro, «Riprodotto da un pad della console» elenca i pad trigger MIDI, e la
  scelta è l’associazione di Impostazioni, Associazioni MIDI, che risponde al messaggio del pad (vedi Da un pad), che
  il riquadro tiene aggiornata quando cambiano il suo suono, il volume, il modo o l’uscita. Il riquadro tocca
  quell’associazione solo finché è esattamente il suono che il riquadro vi ha messo: se nel frattempo il pad fa altro,
  o se l’associazione è stata tolta in Impostazioni, il riquadro lascia il pad e dice che cosa fa ora il pad.
  Scegliere un pad «già impostato» ne sostituisce l’azione, nomina l’azione che se ne va e offre «Annulla». Il
  riquadro ricorda la console del suo pad, così una seconda console non riceve mai lo stesso numero; un pad appartiene
  a un solo riquadro; un riquadro Tieni su un pad che non invia il rilascio lo dice: il suono suonerebbe fino alla
  fine;
- una scorciatoia da tastiera globale, in modalità avanzata: il riquadro compare allora in Impostazioni, Scorciatoie
  da tastiera, come «Riproduci NAME sul soundboard», con il comando che fa la stessa cosa. Scegli di nuovo i tasti
  perché il desktop lo chieda;
- la riga di comando e l’API locale: `openstentor sound play NAME`, `sound.play` con `name`. Un nome sconosciuto è
  `unknown_sound`, un nome che due riquadri condividono è `invalid_params`, un suono che non c’è più è `failed`, e
  quando l’applicazione non è in esecuzione `sound play` è `not_running`, come gli altri comandi che ne hanno bisogno.
  Un riquadro che suona finché è tenuto suona fino alla fine quando lo si chiede così. In rete (WebSocket, OSC) gli
  errori non portano mai il percorso di un file: un suono che non c’è più è indicato solo dal nome del suo riquadro.

Un suono fermato (Esc, un rilascio, `sound.stop`, la rimozione del riquadro) mentre il suo file era ancora in
conversione non parte quando la conversione finisce. Al massimo 16 suoni suonano insieme. Un suono non parte mai da
solo all’apertura dell’applicazione, né dopo un’importazione: solo una pressione, un pad, una scorciatoia o un comando
ne avvia uno. In modalità dimostrazione non si sente nulla.

## Desktop: notifiche, scorciatoie da tastiera e area di notifica

Queste tre cose vivono nell’applicazione, non in un programma a parte, e agiscono solo tramite i comandi qui sopra, con
le stesse protezioni: sulla console non viene scritto nulla che la riga di comando non potrebbe scrivere.

### Notifiche

Impostazioni, Notifiche ha un interruttore per ciascuna. Sono tutte attive tranne l’ultima.

| Notifica | Quando | Pulsante |
|---|---|---|
| Console persa durante la registrazione | una console che stava registrando non risponde più | |
| Spazio di registrazione quasi pieno | restano meno di 15 minuti di registrazione, una volta per registrazione | |
| Registrazione terminata | una registrazione finisce: ne viene detta la durata | Copiala: apre la pagina Registrazioni sulla registrazione più recente, la copia non viene avviata |
| Copia o esportazione lunga finita | l’operazione è durata più di 20 secondi e la finestra non è in primo piano | |
| Console tornata | la console risponde di nuovo dopo essere sparita | |

Le regole: mentre una registrazione è in corso, parlano solo le prime due. Non si dice nulla di ciò che hai appena
fatto nella finestra (una registrazione terminata o una copia finita mentre la finestra è in primo piano resta
silenziosa), e un solo evento dà una sola notifica. Una console che viene solo riletta dopo un intoppo non è «sparita».

Linux e i BSD usano il servizio del desktop, `org.freedesktop.Notifications`, a cui rispondono GNOME, KDE e gli altri
desktop e che un Flatpak può chiamare (il suo manifesto lo permette). Windows mostra un toast creato da PowerShell, con
il nome OpenStentor, e macOS usa `osascript`; per ora nessuno dei due mostra un pulsante. Quando il sistema rifiuta, il
messaggio resta nella finestra.

### Scorciatoie da tastiera globali

Impostazioni, Scorciatoie da tastiera elenca che cosa fa ogni scorciatoia:

| Azione | Riga di comando |
|---|---|
| Avvia o ferma la registrazione | `openstentor record toggle` |
| Aggiungi un marker | `openstentor record marker` |
| Tutto in mute (emergenza); una seconda pressione riattiva i canali che aveva messo in mute | `openstentor mute-all toggle` |
| Metti in mute o riattiva il canale da 1 a 9 | `openstentor channel N mute toggle` |
| Premi il pad da 1 a 8 del banco mostrato | `openstentor pad shown N` |
| Ascolta il canale da 1 a 6 | `openstentor channel N listen toggle` |

Tutto in mute ricorda, per ogni console, i canali che mette in mute. Finché alcuni sono ancora in mute, la pressione
successiva riattiva quelli e nient’altro: un canale che hai messo in mute tu resta in mute, e uno che hai riaperto nel
frattempo non torna in mute. Se hai messo in mute tutti i canali tu, una pressione non fa nulla. Il comando non ha
questa memoria: quando tutti i canali sono in mute, `mute-all toggle` li riattiva tutti.

All’inizio nessun tasto è impostato, e OpenStentor non ne sceglie mai uno. Dove il desktop offre il portale
GlobalShortcuts (GNOME 48 e successivi, KDE, su Wayland e spesso su X11), il pulsante «Scegli i tasti» registra le
scorciatoie e il desktop mostra una finestra tutta sua, in cui scegli ogni tasto. Il desktop le conserva e, una volta
scelti, i tasti vengono registrati di nuovo a ogni avvio. La pressione di un tasto è una sola azione, anche se la
finestra ha il focus e la sente a sua volta: la stessa azione sentita due volte entro 0,4 s viene eseguita una volta
sola, e un tasto tenuto premuto agisce una volta sola. Quando il portale si riavvia, le scorciatoie vengono registrate
di nuovo; quando il desktop le chiude, la finestra e le impostazioni lo dicono.

Su Windows, su macOS e sui desktop senza il portale, OpenStentor non imposta ancora alcuna scorciatoia da sé. La pagina
lo dice e dà il comando esatto di ogni azione con un pulsante Copia: associalo nelle impostazioni della tastiera del
tuo sistema. Con un Flatpak il comando è `flatpak run --command=openstentor io.github.baptgosse.OpenStentor ...`.

### L’icona dell’area di notifica

Finché l’applicazione resta in background (Impostazioni, In background), la sua icona è un disco rosso durante una
registrazione, arancione quando tutti i canali sono in mute e grigio quando una console è assente; il suggerimento
dice la stessa cosa nella tua lingua. Il suo menu contiene lo stato, Avvia la registrazione o Ferma la registrazione,
Tutto in mute o Riattiva i canali, Aggiungi un marker, Mostra OpenStentor ed Esci.

GNOME non disegna alcuna icona del genere senza la sua estensione «AppIndicator and KStatusNotifierItem Support».
Quando non ne trova nessuna, Impostazioni lo dice, e chiudere la finestra chiude l’applicazione invece di nasconderla
in un’area di notifica che non compare mai.

Per le immagini, `OPENSTENTOR_DESKTOP_STATE` accetta parole in modalità demo: `shortcuts-bound` (tasti di esempio),
`shortcuts-none` (nessun portale), `shortcuts-failed`, `notifications-none`; gli stati `tray-gnome` e `tray-ok` di
Impostazioni arrivano con `--state`. Una dimostrazione non invia mai una notifica al desktop e non vi registra mai una
scorciatoia.

## Preferenze

| Chiave | Predefinito | Significato |
|---|---|---|
| `api_socket` | `true` | il socket locale (e l’istanza unica) |
| `bridge_listen` | `"127.0.0.1"` | indirizzo dei ponti WebSocket e OSC |
| `websocket_enabled`, `websocket_port` | `false`, `9171` | ponte WebSocket |
| `websocket_origins` | `[]` | origini di pagine web ammesse oltre a localhost |
| `osc_enabled`, `osc_port`, `osc_feedback` | `false`, `9172`, `""` | ponte OSC |
| `midi_enabled`, `midi_bindings` | `false`, `[]` | binding MIDI |
| `keep_in_background`, `start_hidden` | `false`, `false` | chiudere la finestra lascia l’applicazione in esecuzione (icona nell’area di notifica, Linux); apertura senza finestra |
| `notify_lost`, `notify_full`, `notify_ended`, `notify_copied`, `notify_back` | `true` per le prime quattro, `false` | le cinque notifiche |
| `shortcuts_chosen` | `false` | le scorciatoie globali sono state scelte una volta: il portale viene interpellato a ogni avvio |
| `physical_level`, `restore`, `board_import`, `unused_files` | `false` | comportamenti in fase di test, vedi sotto |

La pagina Impostazioni dell’applicazione modifica tutte queste preferenze, le applica subito (senza riavvio),
mostra il token su richiesta, lo copia o lo sostituisce, e ha un editor per i binding MIDI con
un pulsante «Impara» che legge il trigger da una pressione di un pad. `physical_level` (predefinito `false`) attiva
il comportamento in fase di test che imposta il livello dei canali fisici; ha interrotto l’audio su una console vera,
quindi lascialo disattivato, a meno che tu non partecipi ai test. `restore` permette di riscrivere uno show salvato,
`board_import` permette a un file di lavagna di sostituire i pad e `unused_files` permette di cancellare suoni
dalla console. Tutti e tre sono stati provati solo su una console simulata: salva il tuo show
sulla console stessa prima di attivarne uno.

Un ponte che non riesce ad avviarsi (porta occupata, indirizzo errato) viene segnalato nel terminale e
l’applicazione continua a funzionare.

## Sicurezza

- Il socket viene creato nella tua cartella di runtime con modalità 0600, e viene controllato l’ID utente di ogni
  processo che si connette, quindi solo i tuoi programmi possono usarlo. Qualsiasi programma eseguito come
  te può quindi controllare la console: è lo scopo dell’interfaccia.
- I socket rimasti dopo un crash vengono sostituiti; un socket che risponde non viene mai sostituito.
- I ponti di rete sono **disattivati in modo predefinito** e legati a localhost. Se imposti `bridge_listen` su un
  altro indirizzo, il WebSocket richiede comunque il suo token e OSC non ha alcuna autenticazione:
  chiunque raggiunga la porta UDP può premere i tuoi pad. Usa OSC solo su una rete fidata.
- I comandi shell vengono solo dai binding del tuo file delle preferenze. Nessun metodo di alcuna
  interfaccia, locale o di rete, può crearne, modificarne o eseguirne uno.
- L’accesso per sviluppatori (`raw.*`) richiede il socket locale e un esplicito `unsafe: true` (`--unsafe`).
  Le credenziali (Wi-Fi, account) non fanno mai parte delle risposte normali; uno show salvato le esclude
  se non chiedi `include_credentials`.
- Le richieste hanno un limite di dimensione e i client lenti vengono scollegati; non c’è un limite di frequenza, quindi non dare
  il token a un programma di cui non ti fidi.
- Il dock per OBS è disattivato in modo predefinito e ascolta solo su `127.0.0.1`. Il suo indirizzo porta un segreto proprio, distinto dal token dell’API e dai telefoni associati: la pagina e il suo WebSocket rifiutano un segreto mancante o sbagliato (401), un `Host` diverso da `127.0.0.1:<porta>` o `localhost:<porta>` e un `Origin` diverso dal proprio (403), e raggiungono solo i metodi e gli argomenti elencati sopra sotto OBS. Chi ha l’indirizzo può premere i tuoi pad e i tasti del dock da questo computer: non condividerlo. «Nuovo indirizzo» lo sostituisce e interrompe i dock aperti.
