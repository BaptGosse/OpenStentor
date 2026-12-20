# Automatisation et commande à distance

Chaque commande de la console peut être scriptée, et plusieurs programmes peuvent s’en servir en même temps.
Un seul processus parle à la console : l’application. Tant qu’elle tourne, la ligne de commande et tous les
autres programmes passent par son **socket local** ; quand elle ne tourne pas, la ligne de commande ouvre la
console elle-même. Les mêmes commandes sont disponibles, si vous les activez, par **WebSocket** et par
**OSC**, et les déclencheurs **MIDI** des pads de la console peuvent lancer n’importe laquelle d’entre elles.

- Version de l’interface : **1** (`api.version`). Elle ne change que lorsqu’un élément est retiré ou
  change de sens ; de nouvelles méthodes et de nouveaux champs peuvent apparaître à tout moment, donc les clients doivent ignorer
  les champs qu’ils ne connaissent pas.
- Les commandes emploient des noms lisibles : une voie est un numéro de 1 à 9 ou un nom, un pad est une banque et un
  pad numéroté à partir de 1. Il n’y a jamais besoin des chemins bruts de l’arbre d’état de la console.

## Ligne de commande

```
openstentor                              # ouvre l’application (un second lancement montre la première fenêtre)
openstentor info | channels | pads | recordings
openstentor channel 3 mute [on|off|toggle]      # voie 3, ou V1, V2, "Combo 1", ou le nom que vous lui avez donné
openstentor channel Alice mute                  # une voie que vous avez nommée Alice sur la page Voies
openstentor channel 3 unmute
openstentor channel 2 listen [on|off|toggle]    # voies physiques seulement
openstentor channel V2 level 80%                # faders virtuels seulement (7 à 9) ; 0.8 marche aussi
openstentor mute-all [on|off|toggle]            # toutes les voies à la fois, pour une urgence
openstentor pad press BANK PAD
openstentor pad shown PAD                       # un pad de la banque que la console affiche en ce moment
openstentor pad save BANK PAD [--cut] [--output DIR]   # enregistre le son d’un pad sur cet ordinateur
openstentor sound play NAME                     # une touche de la table de sons de cet ordinateur, sans tenir compte de la casse
openstentor sound stop [NAME]                   # une touche, ou tous les sons de cet ordinateur
openstentor sound list                          # les touches, page par page
openstentor bank select N | next | previous
openstentor record start|pause|resume|stop|toggle|marker|status
openstentor show list | save [--include-credentials] [--output DIR]   # (aussi : save-show)
openstentor param list | get NAME | set NAME VALUE
openstentor watch [--topic T]... [--channel C]... [--meters [HZ]]
openstentor midi devices | monitor | note CHANNEL NOTE [--velocity V] [--duration MS]
openstentor consoles                                    # toutes les consoles, avec les noms que --console accepte
openstentor raise
openstentor raw get|set PATH NAME [VALUE] --unsafe     # pour les développeurs
openstentor raw watch                                   # chaque changement de propriété (la console pour elle-même)
openstentor realign                                     # dit quels niveaux ne sont pas celui du fader
openstentor completions bash|zsh|fish|elvish|powershell
openstentor man                                         # page de manuel sur la sortie standard
```

`--console NAME|KEY` choisit une console quand plusieurs sont connectées, voir [Plusieurs
consoles](#several-consoles). `--json` affiche le résultat de n’importe quelle commande en JSON, `--demo` utilise la console simulée (`--demo duo` pour la RØDECaster Duo simulée, `--demo pro-ii` ou `--demo` seul pour la Pro II) (et le
socket de démonstration de l’application, si une application de démonstration tourne). Répétez `--demo` pour simuler plusieurs
consoles à la fois : `--demo pro-ii --demo duo`. Codes de sortie : 0 succès, 1 échec, 2 mauvais
usage. `--page PAGE`, `--screenshot FILE` et `--theme light|dark|system` s’appliquent toujours à l’application
sans commande. `--demo` et `--screenshot` sont clairs sans `--theme`, quel que soit l’ordinateur.

Installer les complétions et la page de manuel, par exemple :

```
openstentor completions bash > ~/.local/share/bash-completion/completions/openstentor
openstentor man > ~/.local/share/man/man1/openstentor.1
```

`set PATH NAME VALUE` est désormais `raw set PATH NAME VALUE --unsafe`, et l’ancienne sortie de `watch` est
`raw watch` ; `watch` affiche les événements lisibles ci-dessous.

## Socket local

`$XDG_RUNTIME_DIR/openstentor.sock` (`openstentor-demo.sock` pour `--demo`, `openstentor-demo-duo.sock` pour `--demo duo`, les noms étant joints quand il y en a plusieurs ; `OPENSTENTOR_SOCKET`
remplace le chemin). JSON-RPC 2.0, un message JSON par ligne, UTF-8. Les lignes sont limitées à 64 Kio.
Un client qui lit trop lentement (256 messages de retard) ou qui envoie une ligne trop grande est déconnecté.
Les requêtes sans `id` sont des notifications et ne reçoivent pas de réponse.

```
-> {"jsonrpc":"2.0","id":1,"method":"channel.mute","params":{"channel":3,"muted":true}}
<- {"jsonrpc":"2.0","id":1,"result":{"ok":true}}
-> {"jsonrpc":"2.0","id":2,"method":"channel.mute","params":{"channel":42,"muted":true}}
<- {"jsonrpc":"2.0","id":2,"error":{"code":-32001,"message":"channel 42 does not exist; channels are numbered 1 to 9","data":{"code":"unknown_channel"}}}
```

Les écritures sont mises en file pour la console et reçoivent une réponse immédiate ; lisez l’état (ou abonnez-vous aux événements)
pour en voir l’effet, que la console confirme quelques millisecondes plus tard. Les requêtes groupées ne sont pas
prises en charge.

### Méthodes

| Méthode | Paramètres | Résultat |
|---|---|---|
| `api.version` | aucun | `{api_version, app, app_version}` ; sur le socket local aussi `program`, la copie qui répond, et `folder`, où elle garde ses fichiers |
| `consoles.list` | aucun | `[{number, name, model, state, shown}]`, avec `key` sur le socket local |
| `state.get` | aucun | connexion, console, `channels[]`, banque de pads actuelle, enregistreur |
| `channels.list` | aucun | `[{channel, label, name, title?, virtual, muted, listening, level}]`; `title` est le nom donné à la voie, absent quand il n’y en a pas |
| `channel.mute` | `channel`, `muted` | `{ok}` |
| `channel.listen` | `channel`, `on` (voies physiques) | `{ok}` |
| `channel.level` | `channel`, `level` de 0 à 1 (faders virtuels seulement) | `{ok}` |
| `pads.list` | aucun | `[{bank, pad, kind, name, active, file}]` |
| `pad.press` | `bank` de 1 à 8, `pad` de 1 à 8 | `{ok}` |
| `pad.save` | `bank`, `pad`, `cut` (false), `output` (socket local seulement) | `{folder, files[], skipped[]}` ; chemins sur le socket local seulement |
| `bank.select` / `bank.step` | `bank` / `step` (+1, -1) | `{ok}` |
| `recorder.get` | aucun | `{state, elapsed_ms, destination, remaining_s}` |
| `recorder.start` `pause` `resume` `stop` `marker` | aucun | `{ok}` |
| `recordings.list` | aucun | volumes de stockage, enregistreur, enregistrements |
| `shows.list` | aucun | `[{name, exported_at, firmware, credentials_removed, file, path}]` |
| `show.save` | `include_credentials` (false), `output` (socket local seulement) | `{file, path}` |
| `param.list` / `param.get` / `param.set` | `name` [, `value`] | voir plus bas |
| `midi.note` | `channel` de 1 à 16, `note`, `velocity` (100), `duration_ms` (100, 5000 au plus) | `{ok}` |
| `app.show` | aucun | `{ok}`, fait remonter la fenêtre |
| `sounds.list` | aucun | `{output, pages: [{page, name, tiles: [{name, mode, volume, playing, gone, file}]}]}` ; `file` sur le socket local seulement |
| `sound.play` | `name` | `{ok}` : appuie sur la touche de la table de sons nommée `name` ; aucune console n’est nécessaire |
| `sound.stop` | `name` (tous les sons sans lui) | `{ok, stopped}` |
| `events.subscribe` / `events.unsubscribe` | voir Événements | `{subscribed}` |
| `raw.get` / `raw.set` | `path`, `name` [, `value`], `unsafe: true` | socket local seulement |

`channel` est un numéro (`3`) ou un nom : l’étiquette (`"V1"`), le nom donné à la voie sur la page
Voies (`"Alice"`) ou ce que la voie joue (`"Combo 1"`), sans tenir compte des majuscules. Un numéro
désigne toujours la position, même quand une voie a reçu ce numéro comme nom. L’étiquette est regardée
d’abord ; si elle ne correspond à rien, le nom donné à une voie et ce qu’une voie joue comptent
ensemble : un nom donné à une voie et joué par une autre donne donc `ambiguous_channel`, comme tout nom
qui correspond à plusieurs voies. Les noms donnés aux voies restent sur l’ordinateur : ils ne sont
jamais écrits sur la console, et c’est la console interrogée qui décide quels noms comptent (`--console`).

Un **niveau** ne peut être réglé que sur les faders virtuels. Le niveau d’une voie physique suit son fader
matériel ; l’écrire depuis un programme a coupé le son sur une vraie console, donc c’est refusé.
`raw.set` refuse aussi `mixLevelWithAnchor`.

Une écriture brute de `channelInputSource` est vérifiée comme la page Voies vérifie le choix d’une source. Sans
`unsafe: true` (`--unsafe`), l’erreur dit pourquoi quand la source serait sur deux voies à la fois, ou serait entendue
dès son arrivée (fader levé, voie en écoute, niveau propre dans un mixage, ou fader dont la console ne dit pas la
position). Avec lui, l’écriture passe telle quelle : l’accès brut ne retire jamais une source d’une autre voie.

`recorder.start` demande un enregistreur au repos, `pause` un enregistreur en cours d’enregistrement, `resume` un enregistreur en pause, `stop`
et `marker` un enregistreur en marche ; tout le reste donne `wrong_state` (ce n’est pas une bascule qui ferait le contraire
de ce que vous vouliez). Les commandes de l’enregistreur appuient sur le bouton d’enregistrement comme le fait la console ;
leur effet sur une vraie console n’a pas encore été vérifié.

### OBS, la diffusion, le réseau et les mixages

Ces méthodes concernent l’application, pas une console : elles ne prennent pas de `console`, répondent pareil avec deux consoles connectées, et la ligne de commande répond `not_running` quand l’application ne tourne pas. `obs.scene`, `obs.transition` et `obs.studio` interrogent OBS par son serveur WebSocket, avec l’adresse et le mot de passe d’OBS, Scènes et pads ; `obs.state` et le sujet `obs` disent ce que l’application sait d’OBS tant que « Commander OBS » est activé. `streaming.state`, `streaming.start` et `streaming.stop` pilotent les destinations radio de Diffusion, Radio comme ses touches. `lan.state`, `lan.share` et `lan.output` sont les interrupteurs de Diffusion, Réseau local, avec les mêmes vérifications. `mixes.list`, `mix.strip`, `mix.create`, `mix.channels`, `mix.effect` et `mix.offer` lisent et changent les mixages de Diffusion, Mixages, qui sont les canaux virtuels de la page Ordinateur ; ils n’écrivent jamais dans la console et aucun ne supprime un mixage. Les exemples complets sont dans la [page en anglais](https://github.com/BaptGosse/OpenStentor/blob/main/docs/automation.md).

### Compositions

Une composition est une liste nommée d’étapes qu’une seule pression exécute. `compositions.list` les liste, `composition.run` prend `id` ou `name`, `composition.stop` termine celle qui tourne après son étape en cours, et `composition.answer` répond à la question d’une étape « Demander avant de continuer ». Le sujet `compositions` envoie les états `started`, `step`, `waiting`, `failed`, `done`, `stopped` et `declined`. En ligne de commande : `openstentor composition list`, `composition run Pause`, `composition stop`.

### Plusieurs consoles

Chaque méthode qui concerne une console accepte `console`, en plus de ses propres paramètres : le nom affiché par
l’application (sans tenir compte des majuscules), le numéro de `consoles.list`, les premiers caractères (4 au
moins) de la clé, ou un mot du nom qu’aucune autre console n’a (`duo`). `param.set` avec `"console": "studio"` vise cette console, quelle que soit celle que la fenêtre affiche.

Sans `console`, une commande va à la console qu’affiche la fenêtre principale. Quand deux consoles sont connectées,
ce qui ne peut pas être annulé (les `recorder.*` qui écrivent, `param.set`, `raw.set`, `realign`) est refusé
avec `ambiguous_console` et la liste des noms. Un nom que personne n’a donne `unknown_console`.

Les événements portent `console`, le nom de la console dont ils viennent. `events.subscribe` suit la console
affichée : après un changement, tout son état est renvoyé. Avec `"console": "studio"`, il suit celle-là,
avec `"console": "*"`, toutes.

### Paramètres nommés

`param.get`/`param.set` donnent des noms stables aux valeurs utiles. `param.list` les énumère :

| Nom | Type | Modifiable |
|---|---|---|
| `console.device`, `console.firmware`, `console.show`, `connection.state` | texte | non |
| `recorder.state`, `recorder.elapsed_ms` | texte, entier | non |
| `pads.bank` | entier de 1 à 8 | oui |
| `channel.<n>.label` | texte | non |
| `channel.<n>.mute`, `channel.<n>.listen` | booléen | oui |
| `channel.<n>.level` | nombre de 0 à 1 | oui, faders virtuels |
| `pad.<bank>.<pad>.name`, `pad.<bank>.<pad>.active` | texte, booléen | non |

`<n>` est un numéro ou un nom sans point. Les booléens acceptent `true`/`false`, `on`/`off`, `1`/`0`.

### Événements

`events.subscribe` avec `topics` (vide : tout sauf les vumètres), `channels` (vide : tous) et
`meters_hz` (de 1 à 30, 10 par défaut) transforme la connexion en flux d’événements. Les événements sont des
notifications `{"jsonrpc":"2.0","method":"event","params":{"topic":...}}` :

| Sujet | Champs | Quand |
|---|---|---|
| `connection` | `state`, `detail` | le lien avec la console change : `searching`, `connecting`, `resyncing`, `connected`, `demo`, `no_access`, `busy`, `protection_needed`, `unsupported`, `failed` |
| `channel` | la voie entière comme dans `channels.list` | coupure, écoute, niveau (changements de plus de 0,4 %) ou nom |
| `pad` | `bank`, `pad`, `name`, `active` | un pad démarre ou s’arrête, ou est renommé |
| `bank` | `bank` | la banque affichée sur la console change |
| `recorder` | comme `recorder.get` | changement d’état, et chaque seconde pendant l’enregistrement |
| `meters` | `channels[9]` et `main`, chacun `{peak_db, rms_db, clip}` | seulement sur demande, au plus `meters_hz` par seconde |

Les vumètres viennent de la capture audio de la console par l’application ; `watch` sans
l’application ne peut pas les afficher.

### Codes d’erreur

La chaîne `error.data.code` et le numéro JSON-RPC ne changent jamais :

`parse_error` -32700, `invalid_request` -32600, `method_not_found` -32601, `invalid_params`
-32602, `internal` -32603, `not_connected` -32000, `unknown_channel` -32001, `ambiguous_channel`
-32002, `unknown_pad` -32003, `unknown_parameter` -32004, `read_only` -32005, `not_allowed`
-32006, `wrong_state` -32007, `timeout` -32008, `too_large` -32009, `unsupported` -32010,
`failed` -32011, `not_running` -32012, `unknown_console` -32013, `ambiguous_console` -32014,
`unknown_sound` -32015.

## Exemples

### Shell

```bash
sock="$XDG_RUNTIME_DIR/openstentor.sock"
echo '{"jsonrpc":"2.0","id":1,"method":"channels.list"}' | socat - UNIX-CONNECT:"$sock" | jq '.result[] | select(.muted)'

openstentor channel 3 mute toggle
openstentor --json record status | jq -r .state
openstentor watch --topic recorder | while read -r line; do notify-send "OpenStentor" "$line"; done
```

### Python (bibliothèque standard seulement)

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
while True:                       # les événements arrivent sous forme de notifications
    message = json.loads(oc.file.readline())
    print(message["params"])
```

### OBS

L’application sert elle-même un dock pour OBS. Sur la page OBS, activez **Dock dans OBS** et appuyez sur « Copier », puis dans OBS ouvrez le menu Docks, Docks de navigateur personnalisés, donnez un nom au dock, collez l’adresse et cliquez sur Appliquer. Le dock montre, de haut en bas, une ligne d’état ; les scènes, celle à l’antenne marquée et, en mode studio, l’aperçu marqué et une touche Take (une phrase les remplace quand « Commander OBS » est désactivé ou qu’OBS n’est pas connecté) ; les pads de la banque avec leurs couleurs et leurs noms, et la banque précédente et suivante ; l’enregistreur de la console (durée, démarrer, arrêter, marqueur) ; et une touche de mute pour chaque canal. Il est sombre comme OBS, clair quand le système le demande, se reconnecte tout seul et relâche un pad tenu quand OBS perd le focus.

Sous Linux, OBS n’a ces docks qu’avec X11. Sous Wayland, le menu manque : collez l’adresse dans une fenêtre de navigateur et gardez-la à côté d’OBS, la page est la même. OBS lancé avec `QT_QPA_PLATFORM=xcb` utilise X11, mais l’OBS de Fedora 44 (32.1.1) se ferme alors au démarrage dès qu’il a un dock de navigateur. Le dock a été essayé dans l’OBS 32.2.0 de ses auteurs sous Ubuntu, avec la console simulée.

Le dock est une page à part, désactivée par défaut (`obs_dock_enabled`). Il écoute sur `127.0.0.1` seulement, quoi que dise `bridge_listen`, sur le port 9176 (`obs_dock_port`, visible en mode avancé). Son adresse est `http://127.0.0.1:9176/dock?key=<secret>`. Le secret lui est propre, gardé dans `obs-dock-key` dans le dossier de configuration (lisible par vous seul) ; ce n’est ni le jeton de l’API ni un téléphone appairé, et il n’apparaît dans aucun journal, rapport ou réponse. La page et son WebSocket (`/dock/ws`) répondent 401 sans lui. « Nouvelle adresse » fait un nouveau secret et coupe aussitôt les docks ouverts ; désactiver le dock les coupe aussi. Le dock peut appeler `state.get`, `channels.list`, `pads.list`, `recorder.get`, `channel.mute`, `pad.press`, `pad.hold`, `bank.select`, `bank.step`, `recorder.start`, `recorder.stop`, `recorder.marker`, `obs.state`, `obs.scene`, `obs.transition` et `obs.studio`, et s’abonner aux sujets `connection`, `channel`, `pad`, `bank`, `recorder` et `obs` ; tout le reste est `not_allowed`.

Pour faire un dock à vous, chargez une de vos pages dans le même menu, servie par exemple par `python3 -m http.server --bind 127.0.0.1` (l’origine de la page doit être `localhost`, `127.0.0.1` ou figurer dans les préférences). Activez d’abord le WebSocket et copiez le jeton depuis `~/.config/openstentor/api-token` :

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

Démarrer l’enregistreur de la console depuis OBS, dans un script Python d’OBS (Tools, Scripts) :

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

- Le plus simple : l’action **System, Open** avec `openstentor channel 3 mute toggle`, ou
  `openstentor pad press 1 4`. Chaque appui lance une courte commande qui parle à l’application
  en cours d’exécution.
- Avec retour d’information (une touche qui affiche l’état de la coupure) : Bitfocus Companion avec une connexion OSC ou
  WebSocket générique, en utilisant les adresses et les messages ci-dessous.

### Stream Deck et surfaces de contrôle (Companion)

`integrations/companion/` contient un module pour [Bitfocus Companion](https://bitfocus.io/companion), qui fait d’un Stream Deck (et d’autres surfaces) une surface de contrôle de la console. Il parle au WebSocket de l’application (Réglages, Contrôle à distance ; port 9171 et jeton de `~/.config/openstentor/api-token`). Actions : coupures, faders virtuels, pads, banques, enregistreur, table de sons, OBS, diffusion, partage du son et voies d’un mixage. Retours, variables et préréglages sont fournis ; ce que l’API n’offre pas ne peut pas être une touche. Détails : `integrations/companion/README.md`.

## WebSocket

Désactivé par défaut. Activez-le dans les préférences (`websocket_enabled`) ; il écoute sur
`bridge_listen` (`127.0.0.1` par défaut) et `websocket_port` (9171 par défaut).

- JSON-RPC sur des trames texte, mêmes méthodes et mêmes événements que le socket ; un message par trame, 64 Kio
  au plus.
- Le **jeton est obligatoire** : `ws://127.0.0.1:9171/?token=...` ou `Authorization: Bearer ...`. Il est
  créé une seule fois, lisible par vous seul, dans `~/.config/openstentor/api-token` ; supprimez le fichier et
  redémarrez pour le changer.
- Une requête portant un en-tête `Origin` (une page web) est refusée, sauf si l’hôte est `localhost`,
  `127.0.0.1` ou `[::1]`, ou si l’origine figure dans `websocket_origins`.
- Non disponibles depuis le réseau : `raw.*`, `show.save` avec `output`, les chemins de fichiers dans les réponses.

## Télécommande depuis un téléphone

Une page servie par l’application pour un téléphone ou une tablette du même réseau, sans rien à installer. Elle est désactivée par défaut : activez « Commande à distance depuis un téléphone ou une tablette » dans Réglages, Contrôle à distance ; la page est alors à `http://<adresse de cet ordinateur>:9173/remote`. L’appairage demande le code à 6 chiffres affiché dans les Réglages (valable une fois, 10 minutes, 5 essais) et donne un jeton de 256 bits que le téléphone garde ; l’ordinateur n’en garde que l’empreinte, pour 16 appareils au plus, et « Oublier les appareils appairés » les efface. Un jeton appairé n’ouvre qu’une liste fermée de méthodes (état, voies, pads, enregistreur, diffusion). Le trafic est en HTTP simple : utilisez un réseau de confiance.

## Partager le son sur le réseau local

Le mixage de la console peut être servi sur le réseau local en flux HTTP, RTP ou VBAN : Diffusion, Réseau local, ainsi que les méthodes `lan.state`, `lan.share` et `lan.output` ci-dessus. Voir [local-network.md](https://github.com/BaptGosse/OpenStentor/blob/main/docs/local-network.md).

## OSC

Désactivé par défaut (`osc_enabled`), UDP sur `bridge_listen` et `osc_port` (9172 par défaut). Adresses :

| Adresse | Arguments | Effet |
|---|---|---|
| `/openstentor/channel/<n>/mute` | 1 ou 0 (`i`, `T`, `F`) | couper, rétablir le son |
| `/openstentor/channel/<n>/listen` | 1 ou 0 | écoute activée ou désactivée |
| `/openstentor/channel/<n>/level` | nombre à virgule de 0 à 1 | niveau d’un fader virtuel |
| `/openstentor/pad/<bank>/<pad>` | aucun, ou non nul | appuyer sur un pad (un relâchement à 0 est ignoré) |
| `/openstentor/bank` | entier de 1 à 8 | choisir la banque |
| `/openstentor/bank/next`, `/openstentor/bank/previous` | aucun | banque suivante ou précédente |
| `/openstentor/recorder/start`, `pause`, `resume`, `stop`, `marker` | aucun | enregistreur |
| `/openstentor/show/save` | aucun | enregistrer le show |
| `/openstentor/sync` | aucun | renvoyer toutes les valeurs à l’expéditeur |
| `/openstentor/console/<name>/…` | comme ci-dessus | les mêmes adresses pour une console précise, comme `/openstentor/console/studio/channel/1/mute` |

`<name>` est le nom de la console en minuscules avec des `-` entre ses mots, son numéro, ou le
début de sa clé. Les adresses sans lui visent la console affichée, sauf pour l’enregistreur, qui
l’exige quand plusieurs consoles sont connectées.

Le retour d’information va à `osc_feedback` (`host:port`) ou, s’il est vide, à tous les expéditeurs de la dernière minute
(8 au plus) : `/openstentor/channel/<n>/mute|listen` (`i`), `/level` (`f`),
`/openstentor/pad/<bank>/<pad>/active` (`i`), `/openstentor/bank` (`i`),
`/openstentor/recorder/state` (`s`) et `/elapsed` (`i`, en ms), `/openstentor/connection` (`s`).
Une commande refusée reçoit en réponse `/openstentor/error` et un texte. Les bundles sont acceptés.

## MIDI

La console est un périphérique USB MIDI conforme à la classe (« RODECaster Pro II MIDI 1 »). OpenStentor utilise
directement le fichier de périphérique MIDI brut d’ALSA `/dev/snd/midiC<card>D0`, trouvé grâce à
`/proc/asound/cards` : pas de bibliothèque, pas d’en-têtes ALSA à la compilation, pas de `unsafe`, rien à installer,
et il retrouve la console après un débranchement. (Une liaison avec la crate `midir` a été
envisagée : elle demande les en-têtes de développement d’ALSA et `pkg-config` pour compiler.) Le fichier de périphérique doit être
lisible par vous, ce qui est le cas dans une session de bureau ; le port ne peut servir qu’à un seul programme
à la fois, donc `openstentor midi monitor` et les liaisons s’excluent mutuellement.

`openstentor midi monitor` affiche ce que la console envoie : réglez le déclencheur MIDI d’un pad dans la console
(ou la page Pads) pour qu’il envoie une note, appuyez dessus, puis lisez le canal et le numéro. Ajoutez ensuite des liaisons
à `~/.config/openstentor/preferences.json` :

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

Un déclencheur est `note_on`, `note_off`, `control_change` ou `program_change` avec le `number`, et
éventuellement le `channel` (de 1 à 16) et la `value` (vélocité ou valeur du contrôleur). `api` lance n’importe quelle
commande de ce document. `shell` démarre `program` avec `args` **sans shell** (donc ni
guillemets, ni `&&`, ni tubes : écrivez un script et appelez-le), avec le message dans
`OPENSTENTOR_MIDI_KIND`, `_CHANNEL`, `_NUMBER` et `_VALUE` ; 8 programmes au plus tournent en même temps.
Avec plusieurs consoles, une liaison agit sur la console dont son message est venu ; `console`, un nom ou une
clé placé à côté de `trigger`, l’envoie à une autre, et `source`, la clé entière d’une console, la fait répondre à
cette console seulement. Les programmes `shell` reçoivent le nom dans
`OPENSTENTOR_CONSOLE`. `midi.note` envoie des notes à la console, ce qui ne fait
quelque chose que si la console est réglée pour réagir à l’entrée MIDI. Une liaison qui appuie sur un pad ou envoie une
note ne repart pas dans les 0,4 seconde qui suivent, pour que la réponse de la console ne la relance pas sans fin.

### Faire quelque chose sur cet ordinateur

Trois actions de plus agissent sur l’ordinateur et non sur la console. Elles sont écrites par la page Pads (plus bas)
et peuvent l’être à la main :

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

- `sound` joue un fichier avec le programme qui joue les écoutes de la bibliothèque (`pw-play` sous Linux,
  `afplay` sous macOS, OpenStentor lui-même sous Windows). `output` est le nom d’un nœud du système audio,
  tel que `pw-dump` le donne, et c’est la sortie habituelle en son absence : Linux seulement. `volume` va de 0 à 100
  (100 en son absence), Linux et macOS seulement. `mode` vaut `toggle` (par défaut : un appui le démarre, l’appui
  suivant l’arrête), `one_shot` (chaque appui le joue depuis le début, jusqu’à sa fin) ou `hold` (il joue tant que le
  pad est tenu : le pad doit aussi envoyer son relâchement, ce qu’une note fait avec un note off et un contrôleur avec
  toute autre valeur que celle de l’appui, ou avec 0 quand le déclencheur n’a pas de `value` ; il s’arrête aussi quand
  la console disparaît). Plusieurs sons jouent ensemble, seize au plus. Un fichier que le lecteur ne sait pas lire (un MP3,
  par exemple) est converti une fois avec `ffmpeg` et la copie est gardée dans le dossier de cache.
- `keys` appuie sur un raccourci : les modificateurs `Ctrl`, `Alt`, `Shift` et `Super`, puis une touche, comme `F5`,
  `Space`, `Page Down` ou une lettre. Le bureau doit l’autoriser, voir plus bas.
- `stop_sounds` arrête tous les sons que les liaisons ont lancés. La même action est dans la liste de l’éditeur de
  Réglages, Liaisons MIDI, sous le nom « Arrêter tous les sons de cet ordinateur ».

Le son sort de l’ordinateur, pas de la console. Pour l’amener dans le stream, donnez à `output` le nœud d’une voie de
la console (la page Ordinateur les liste) : il arrive alors dans le mixage par le fader qui porte cette voie.

Sous Linux, l’appui sur des touches passe par le portail RemoteDesktop (`org.freedesktop.portal.RemoteDesktop`), que
GNOME et KDE proposent : OpenStentor ne demande que le clavier, avec `persist_mode` 2 (jusqu’à révocation), et garde le
jeton de restauration dans `keyboard-token` dans le dossier d’état, pour que le bureau ne demande qu’une fois. Il
envoie ensuite les symboles de touches avec `NotifyKeyboardKeysym`, modificateurs d’abord et relâchés en dernier. Rien
n’est pressé avant que la personne ait choisi « Autoriser l’appui sur les touches » dans l’éditeur du pad. Si la
permission a été retirée, le bureau peut demander une fois lors d’un appui ; s’il refuse, ou si personne ne répond en
20 secondes, le jeton est oublié et le pad propose de nouveau « Autoriser l’appui sur les touches ». Un raccourci qui
ne peut pas être pressé en une seconde est abandonné, pour qu’il n’aille pas à une autre fenêtre. Vous seul pouvez lire
le jeton. Sous Windows et macOS, et sur un bureau sans ce portail, `keys` ne fait
rien et la page Pads le dit.

Rien de tout cela ne marche tant qu’OpenStentor ne tourne pas : les liaisons sont exécutées par l’application, qui doit
tourner, en arrière-plan quand la fenêtre est fermée (Réglages, Arrière-plan, « Rester actif en arrière-plan »).

### Depuis un pad

Dans l’éditeur d’un pad à déclencheur MIDI, « Sur cet ordinateur » choisit ce que le pad fait ici : rien, jouer un son,
appuyer sur un raccourci clavier, lancer une commande, ou une action d’OpenStentor. Le choix est une liaison de cette
même liste : l’éditeur trouve la liaison dont le déclencheur répond au message du pad (le canal et le numéro de la
note ou du contrôleur du pad ; pour un pad qui n’a pas de message à lui, le contrôleur 0 à 63 sur le canal 1, numéroté
comme le pad) et la crée, la modifie ou la retire. Elle apparaît dans Réglages, Liaisons MIDI, où on peut la renommer
ou la supprimer, et un son ou un raccourci y est gardé tel quel. La liaison porte la clé de la console dans `source`.
Dans les arguments d’une commande, celui qui contient des espaces se met entre guillemets droits.

Choisir quelque chose n’active jamais « Exécuter les liaisons » : tant que c’est désactivé, le pad dit qu’il ne fait
rien et combien d’autres liaisons seraient exécutées, avec une touche pour l’activer. Un choix incomplet laisse ce que
le pad faisait, et la page dit ce que c’est. « Rien » retire la liaison, avec une annulation sur la page. Toute autre
liaison qu’un appui ou un relâchement du pad exécute est listée aussi : celle qui est pour ce pad seul peut y être
retirée ; celle qui vaut pour tout canal, toute valeur d’un contrôleur ou, avec plusieurs consoles, toute console, ne
se modifie que dans les Réglages.

Quand deux pads envoient le même message, ou un pad celui de la touche d’enregistrement (contrôleur 17 sur le canal 1,
1 puis 0), l’éditeur le dit et propose le plus petit numéro que rien d’autre n’envoie. L’utiliser écrit `padTriggerCustom` et `padTriggerControl` de ce pad par la même écriture que les lignes
« Message propre » et « Contrôleur ». La liaison d’un pad suit son message quand il change dans l’éditeur, sauf si un
autre pad envoie l’ancien ou le nouveau, ou si le nouveau a déjà une liaison : elle reste alors sur l’ancien message, et
la page le dit avec une touche pour la retirer.

### Scènes OBS depuis un pad

Un pad peut changer la scène d’OBS Studio, ou démarrer et arrêter son enregistrement ou sa diffusion. OpenStentor parle au serveur WebSocket d’OBS 28 et suivants (Outils, Paramètres du serveur WebSocket ; port 4455). Dans l’éditeur d’un pad, « Commander OBS » propose « Changer de scène dans OBS » et le démarrage ou l’arrêt de l’enregistrement et de la diffusion ; les liaisons sont `obs_scene`, `obs_recording` et `obs_streaming`. Le mot de passe est gardé dans OBS, Scènes et pads, dans un fichier lisible par vous seul, et n’est jamais écrit dans un journal. Un problème n’est dit qu’une fois, et tout cela ne marche que tant qu’OpenStentor tourne.

### Mener une émission avec OBS

L’onglet Scènes et pads de la page OBS fait de la console un petit mélangeur vidéo : « Commander OBS » garde une connexion qui suit les scènes, le mode studio, l’enregistrement, la diffusion et les entrées audio. Les pads vidéo de la console peuvent piloter OBS, et une banque de pads peut servir de sélecteur de scènes (liaisons `obs_switch` et `obs_take`, transition en coupure ou fondu). Le tally allume les pads en rouge pour la scène à l’antenne et en vert pour l’aperçu. D’autres actions existent : `obs_source`, `obs_mute`, `obs_replay`, `obs_screenshot`, `obs_virtual_cam`, et un fader virtuel peut suivre le volume d’une entrée de -100 à +26 dB. Le détail de chaque requête est dans la [page en anglais](https://github.com/BaptGosse/OpenStentor/blob/main/docs/automation.md).

## La table de sons de cet ordinateur

La page Pads a deux côtés, « Sur la console » et « Sur cet ordinateur ». Le second est une table de touches qui jouent
des sons de la bibliothèque sur cet ordinateur : autant de touches que vous voulez, dans des pages que vous nommez.
Une touche a un nom, une couleur, un son, un volume et une manière d’agir : bascule (un appui joue, un nouvel appui
arrête), une fois (chaque appui le joue depuis le début) ou maintenu (il joue tant qu’on appuie). Une touche qui joue
montre où elle en est et s’arrête quand on appuie de nouveau dessus ; Échap, la touche « Arrêter tous les sons » et le
raccourci global du même nom arrêtent tout. Les fichiers s’ajoutent en les déposant sur la table, depuis la
bibliothèque, ou depuis un pad sonore (« Ajouter à la table de sons » dans son menu, quand le son est dans la
bibliothèque sous le même nom). Les touches se déplacent en les faisant glisser, ou avec Ctrl et les flèches. Un son
dont le fichier a disparu est marqué « Manquant » et peut être remplacé par un autre.

La sortie se choisit une fois pour la table : la sortie habituelle du système, ou une voie de la console, qui amène le
son dans le stream par le fader de cette voie. Rien n’est écrit sur la console. La table est gardée dans
`soundboard.json` du dossier de données, écrit dans un fichier temporaire puis renommé. Elle porte un `version` ; seul
un fichier absent est une table vide, un fichier illisible est laissé tel quel, et un fichier dont la version est plus
haute que celle que ce programme écrit est montré autant qu’il se lit et n’est jamais récrit, pour que rien de ce
qu’une version plus récente a gardé ne se perde.

Une touche peut être jouée par :

- un clic ou un toucher sur la page ;
- un pad de la console : dans l’éditeur de la touche, « Jouée par un pad de la console » liste les pads déclencheurs
  MIDI, et le choix est la liaison de Réglages, Liaisons MIDI, qui répond au message du pad (voir Depuis un pad), que
  la touche tient à jour quand son son, son volume, son mode ou la sortie changent. La touche ne touche à cette
  liaison que tant qu’elle est exactement le son que la touche y a mis : si le pad fait autre chose entre-temps, ou si
  la liaison a été retirée dans Réglages, la touche lâche le pad et dit ce que le pad fait maintenant. Choisir un pad
  « déjà réglé » remplace son action, nomme l’action qui s’en va et propose « Annuler ». La touche retient la console
  de son pad, si bien qu’une seconde console ne reçoit jamais le même numéro ; un pad appartient à une seule touche ;
  une touche Maintenu sur un pad qui n’envoie pas de relâchement le dit : le son jouerait jusqu’au bout ;
- un raccourci clavier global, en mode avancé : la touche est alors listée dans Réglages, Raccourcis clavier, sous le
  nom « Jouer NAME sur la table de sons », avec la commande qui fait la même chose. Choisissez de nouveau les touches
  pour que le bureau le demande ;
- la ligne de commande et l’API locale : `openstentor sound play NAME`, `sound.play` avec `name`. Un nom inconnu donne
  `unknown_sound`, un nom que deux touches partagent donne `invalid_params`, un son disparu donne `failed`, et quand
  l’application ne tourne pas `sound play` donne `not_running`, comme les autres commandes qui en ont besoin. Une
  touche qui joue tant qu’elle est tenue joue jusqu’au bout quand on la demande ainsi. Sur le réseau (WebSocket, OSC),
  les erreurs ne portent jamais le chemin d’un fichier : un son disparu n’est dit que par le nom de sa touche.

Un son qui a été arrêté (Échap, un relâchement, `sound.stop`, le retrait de la touche) alors que son fichier était
encore en conversion ne démarre pas à la fin de la conversion. Seize sons jouent ensemble au plus. Un son ne démarre
jamais tout seul à l’ouverture de l’application, ni après un import : seuls un appui, un pad, un raccourci ou une
commande en démarrent un. En mode démonstration, rien ne s’entend.

## Bureau : notifications, raccourcis clavier et zone de notification

Ces trois fonctions vivent dans l’application, pas dans un programme à part, et n’agissent que par les commandes
ci-dessus, avec les mêmes garde-fous : rien n’est écrit sur la console que la ligne de commande ne pourrait pas écrire.

### Notifications

Réglages, Notifications a un interrupteur pour chacune. Toutes sont activées sauf la dernière.

| Notification | Quand | Bouton |
|---|---|---|
| Console perdue pendant un enregistrement | une console qui enregistrait ne répond plus | |
| Espace d’enregistrement presque plein | il reste moins de 15 minutes d’enregistrement, une fois par enregistrement | |
| Enregistrement terminé | un enregistrement se termine : sa durée est indiquée | La copier : ouvre la page Enregistrements sur l’enregistrement le plus récent, la copie n’est pas lancée |
| Longue copie ou export terminé | l’opération a duré plus de 20 secondes et la fenêtre n’est pas au premier plan | |
| Console de retour | la console répond de nouveau après avoir disparu | |

Les règles : pendant qu’un enregistrement tourne, seules les deux premières parlent. Rien n’est dit de ce que vous
venez de faire dans la fenêtre (un enregistrement terminé ou une copie finie pendant que la fenêtre est au premier
plan reste silencieux), et un seul événement donne une seule notification. Une console qu’on relit seulement après un
accroc n’est pas « absente ».

Linux et les BSD utilisent le service du bureau, `org.freedesktop.Notifications`, auquel répondent GNOME, KDE et les
autres bureaux et qu’un Flatpak peut appeler (son manifeste l’autorise). Windows affiche un toast fabriqué par
PowerShell, sous le nom OpenStentor, et macOS utilise `osascript` ; ni l’un ni l’autre n’affiche de bouton pour
l’instant. Quand le système refuse, le message reste dans la fenêtre.

### Raccourcis clavier globaux

Réglages, Raccourcis clavier indique ce que fait chaque raccourci :

| Action | Ligne de commande |
|---|---|
| Démarrer ou arrêter l’enregistrement | `openstentor record toggle` |
| Ajouter un marqueur | `openstentor record marker` |
| Tout mettre en muet (urgence) ; un second appui réactive les voies qu’il avait coupées | `openstentor mute-all toggle` |
| Couper ou réactiver le son de la voie 1 à 9 | `openstentor channel N mute toggle` |
| Appuyer sur le pad 1 à 8 de la banque affichée | `openstentor pad shown N` |
| Écouter la voie 1 à 6 | `openstentor channel N listen toggle` |

Tout mettre en muet retient, pour chaque console, les voies qu’il coupe. Tant que certaines sont encore en muet,
l’appui suivant réactive celles-là et rien d’autre : une voie que vous avez coupée vous-même reste en muet, et une
voie que vous avez rouverte depuis n’est pas coupée de nouveau. Quand vous avez coupé toutes les voies vous-même, un
appui ne fait rien. La commande n’a pas cette mémoire : une fois toutes les voies en muet, `mute-all toggle` les
réactive toutes.

Aucune touche n’est définie au départ, et OpenStentor n’en choisit jamais. Là où le bureau propose le portail
GlobalShortcuts (GNOME 48 et suivants, KDE, sous Wayland et souvent sous X11), le bouton « Choisir les touches »
enregistre les raccourcis et le bureau affiche sa propre fenêtre, où vous choisissez chaque touche. Le bureau les
garde et, une fois choisis, ils sont enregistrés de nouveau à chaque démarrage. Un appui sur une touche est une seule
action, même si la fenêtre a le focus et l’entend aussi : la même action entendue deux fois en moins de 0,4 s ne
s’exécute qu’une fois, et une touche maintenue enfoncée n’agit qu’une fois. Quand le portail redémarre, les raccourcis
sont enregistrés de nouveau ; quand le bureau y met fin, la fenêtre et les réglages le disent.

Sous Windows, macOS et sur les bureaux sans portail, OpenStentor ne définit pas encore de raccourci lui-même. La page
le dit et donne la commande exacte de chaque action avec un bouton Copier : associez-la dans les réglages du clavier de
votre système. Avec un Flatpak, la commande est `flatpak run --command=openstentor io.github.baptgosse.OpenStentor ...`.

### L’icône de la zone de notification

Tant que l’application reste en arrière-plan (Réglages, Arrière-plan), son icône est un disque rouge pendant un
enregistrement, orange quand toutes les voies sont en muet et gris quand une console est absente ; son infobulle le
dit dans votre langue. Son menu contient l’état, Démarrer ou Arrêter l’enregistrement, Tout mettre en muet ou
Réactiver les voies, Ajouter un marqueur, Afficher OpenStentor et Quitter.

GNOME ne dessine aucune icône de ce genre sans son extension « AppIndicator and KStatusNotifierItem Support ». Quand
aucune n’est trouvée, Réglages le dit, et fermer la fenêtre quitte l’application au lieu de la cacher dans une zone de
notification qui n’apparaît jamais.

Pour les captures d’écran, `OPENSTENTOR_DESKTOP_STATE` accepte des mots en mode démo : `shortcuts-bound` (touches
d’exemple), `shortcuts-none` (pas de portail), `shortcuts-failed`, `notifications-none` ; les états `tray-gnome` et
`tray-ok` de Réglages viennent avec `--state`. Une démonstration n’envoie jamais de notification au bureau et n’y
enregistre jamais de raccourci.

## Préférences

| Clé | Par défaut | Sens |
|---|---|---|
| `api_socket` | `true` | le socket local (et l’instance unique) |
| `bridge_listen` | `"127.0.0.1"` | adresse des passerelles WebSocket et OSC |
| `websocket_enabled`, `websocket_port` | `false`, `9171` | passerelle WebSocket |
| `websocket_origins` | `[]` | origines de pages web autorisées en plus de localhost |
| `osc_enabled`, `osc_port`, `osc_feedback` | `false`, `9172`, `""` | passerelle OSC |
| `midi_enabled`, `midi_bindings` | `false`, `[]` | liaisons MIDI |
| `keep_in_background`, `start_hidden` | `false`, `false` | fermer la fenêtre laisse l’application tourner (icône dans la zone de notification, Linux) ; ouvrir sans fenêtre |
| `notify_lost`, `notify_full`, `notify_ended`, `notify_copied`, `notify_back` | `true` pour les quatre premières, `false` | les cinq notifications |
| `shortcuts_chosen` | `false` | les raccourcis globaux ont été choisis une fois : le portail est interrogé à chaque démarrage |
| `physical_level`, `restore`, `board_import`, `unused_files` | `false` | comportements en cours de test, voir plus bas |

La page Réglages de l’application modifie toutes ces clés, les applique aussitôt (sans redémarrage),
affiche le jeton sur demande, le copie ou le remplace, et propose un éditeur pour les liaisons MIDI avec
un bouton « Apprendre » qui lit le déclencheur à partir d’un appui sur un pad. `physical_level` (`false` par défaut) active
le comportement en cours de test qui règle le niveau des voies physiques ; il a coupé le
son sur une vraie console, donc laissez-le désactivé sauf si vous aidez à le tester. `restore` permet de réécrire un show enregistré
sur la console, `board_import` permet à un fichier de tableau de remplacer des pads et `unused_files` permet de supprimer des sons
de la console. Ces trois comportements n’ont été essayés que sur une console simulée : enregistrez votre show sur
la console elle-même avant d’en activer un.

Une passerelle qui ne peut pas démarrer (port pris, mauvaise adresse) est signalée dans le terminal et
l’application continue de tourner.

## Sécurité

- Le socket est créé dans votre dossier d’exécution avec le mode 0600, et l’identifiant d’utilisateur de chaque
  processus qui se connecte est vérifié : seuls vos propres programmes peuvent donc s’en servir. Tout programme exécuté
  sous votre identité peut ainsi commander la console : c’est le but de l’interface.
- Les sockets périmés laissés par un plantage sont remplacés ; un socket qui répond n’est jamais remplacé.
- Les passerelles réseau sont **désactivées par défaut** et liées à localhost. Si vous réglez `bridge_listen` sur
  une autre adresse, le WebSocket exige toujours son jeton et OSC n’a aucune authentification :
  quiconque peut joindre le port UDP peut appuyer sur vos pads. Gardez OSC sur un réseau de confiance.
- Les commandes shell ne viennent jamais que des liaisons de votre propre fichier de préférences. Aucune méthode d’aucune
  interface, locale ou réseau, ne peut en créer, en modifier ou en lancer une.
- L’accès développeur (`raw.*`) demande le socket local et un `unsafe: true` explicite (`--unsafe`).
  Les identifiants (Wi-Fi, comptes) ne font jamais partie des réponses normales ; un show enregistré les omet
  sauf si vous demandez `include_credentials`.
- La taille des requêtes est limitée et les clients lents sont déconnectés ; il n’y a pas de limite de débit, donc ne donnez pas
  le jeton à un programme en qui vous n’avez pas confiance.
- Le dock pour OBS est désactivé par défaut et n’écoute que sur `127.0.0.1`. Son adresse porte un secret qui lui est propre, distinct du jeton de l’API et des téléphones appairés : la page et son WebSocket refusent un secret absent ou faux (401), un `Host` autre que `127.0.0.1:<port>` ou `localhost:<port>` et une `Origin` autre que la leur (403), et n’atteignent que les méthodes et les sujets listés plus haut sous OBS. Quiconque a l’adresse peut appuyer sur vos pads et sur les touches du dock depuis cet ordinateur : ne la partagez pas ; « Nouvelle adresse » la remplace et coupe les docks ouverts.
