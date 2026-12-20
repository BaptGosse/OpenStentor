# Automatización y control remoto

Todos los controles de la consola se pueden automatizar con scripts, y varios programas pueden usarlos a la vez.
Solo un proceso habla con la consola: la aplicación. Mientras se ejecuta, la línea de comandos y todos los
demás programas pasan por su **socket local**; cuando no se ejecuta, la línea de comandos abre la
consola por sí misma. Los mismos comandos están disponibles, cuando los activas, por **WebSocket** y
por **OSC**, y los disparadores **MIDI** de los pads de la consola pueden iniciar cualquiera de ellos.

- Versión de la interfaz: **1** (`api.version`). Solo cambia cuando se elimina algo o
  cambia su significado; en cualquier momento pueden aparecer métodos y campos nuevos, así que los clientes deben ignorar
  los campos que no conozcan.
- Los comandos usan nombres comprensibles: un canal es un número del 1 al 9 o un nombre, un pad es un banco y un
  pad contados desde 1. Nunca hacen falta las rutas internas del árbol de estado de la consola.

## Línea de comandos

```
openstentor                              # abre la aplicación (un segundo inicio muestra la primera ventana)
openstentor info | channels | pads | recordings
openstentor channel 3 mute [on|off|toggle]      # canal 3, o V1, V2, "Combo 1", o el nombre que le diste
openstentor channel Alice mute                  # un canal al que llamaste Alice en la página Canales
openstentor channel 3 unmute
openstentor channel 2 listen [on|off|toggle]    # solo canales físicos
openstentor channel V2 level 80%                # solo faders virtuales (7 a 9); 0.8 también vale
openstentor mute-all [on|off|toggle]            # todos los canales a la vez, para una emergencia
openstentor pad press BANK PAD
openstentor pad shown PAD                       # un pad del banco que la consola muestra ahora
openstentor pad save BANK PAD [--cut] [--output DIR]   # guarda el sonido de un pad en este ordenador
openstentor sound play NAME                     # un botón del soundboard de este PC, sin distinguir mayúsculas
openstentor sound stop [NAME]                   # un botón, o todos los sonidos de este PC
openstentor sound list                          # los botones, página por página
openstentor bank select N | next | previous
openstentor record start|pause|resume|stop|toggle|marker|status
openstentor show list | save [--include-credentials] [--output DIR]   # (también: save-show)
openstentor param list | get NAME | set NAME VALUE
openstentor watch [--topic T]... [--channel C]... [--meters [HZ]]
openstentor midi devices | monitor | note CHANNEL NOTE [--velocity V] [--duration MS]
openstentor consoles                                    # todas las consolas, con los nombres que acepta --console
openstentor raise
openstentor raw get|set PATH NAME [VALUE] --unsafe     # solo para desarrolladores
openstentor raw watch                                   # cada cambio de una propiedad (la consola para sí misma)
openstentor realign                                     # indica qué niveles no son el del fader
openstentor completions bash|zsh|fish|elvish|powershell
openstentor man                                         # página de manual en la salida estándar
```

`--console NAME|KEY` elige una consola cuando hay varias conectadas, mira [Varias
consolas](#several-consoles). `--json` imprime el resultado de cualquier comando en JSON, `--demo` usa la consola simulada (`--demo duo` la RØDECaster Duo simulada, `--demo pro-ii` o `--demo` solo la Pro II) (y el
socket de demostración de la aplicación, si se está ejecutando una aplicación de demostración). Repite `--demo` para simular varias
consolas a la vez: `--demo pro-ii --demo duo`. Códigos de salida: 0 éxito, 1 fallo, 2 uso
incorrecto. `--page PAGE`, `--screenshot FILE` y `--theme light|dark|system` siguen aplicándose a la aplicación
sin ningún comando. `--demo` y `--screenshot` salen en tema claro si no se indica `--theme`, sea cual sea el ordenador.

Para instalar los autocompletados y la página de manual, por ejemplo:

```
openstentor completions bash > ~/.local/share/bash-completion/completions/openstentor
openstentor man > ~/.local/share/man/man1/openstentor.1
```

`set PATH NAME VALUE` es ahora `raw set PATH NAME VALUE --unsafe`, y la antigua salida de `watch` es
`raw watch`; `watch` imprime los eventos legibles que se describen más abajo.

## Socket local

`$XDG_RUNTIME_DIR/openstentor.sock` (`openstentor-demo.sock` para `--demo`, `openstentor-demo-duo.sock` para `--demo duo`, y los nombres unidos si hay varios; `OPENSTENTOR_SOCKET`
sustituye la ruta). JSON-RPC 2.0, un mensaje JSON por línea, UTF-8. Las líneas están limitadas a 64 KiB.
Un cliente que lee demasiado despacio (256 mensajes de retraso) o que envía una línea demasiado larga se desconecta.
Las peticiones sin `id` son notificaciones y no reciben respuesta.

```
-> {"jsonrpc":"2.0","id":1,"method":"channel.mute","params":{"channel":3,"muted":true}}
<- {"jsonrpc":"2.0","id":1,"result":{"ok":true}}
-> {"jsonrpc":"2.0","id":2,"method":"channel.mute","params":{"channel":42,"muted":true}}
<- {"jsonrpc":"2.0","id":2,"error":{"code":-32001,"message":"channel 42 does not exist; channels are numbered 1 to 9","data":{"code":"unknown_channel"}}}
```

Las escrituras se ponen en cola para la consola y se responden de inmediato; lee el estado (o suscríbete a los eventos)
para ver el efecto, que la consola confirma unos milisegundos después. No se admiten
las peticiones por lotes.

### Métodos

| Método | Parámetros | Resultado |
|---|---|---|
| `api.version` | ninguno | `{api_version, app, app_version}`; en el socket local también `program`, la copia que responde, y `folder`, donde guarda sus archivos |
| `consoles.list` | ninguno | `[{number, name, model, state, shown}]`, con `key` en el socket local |
| `state.get` | ninguno | conexión, consola, `channels[]`, banco de pads actual, grabadora |
| `channels.list` | ninguno | `[{channel, label, name, title?, virtual, muted, listening, level}]`; `title` es el nombre dado al canal, ausente cuando no hay ninguno |
| `channel.mute` | `channel`, `muted` | `{ok}` |
| `channel.listen` | `channel`, `on` (canales físicos) | `{ok}` |
| `channel.level` | `channel`, `level` de 0 a 1 (solo faders virtuales) | `{ok}` |
| `pads.list` | ninguno | `[{bank, pad, kind, name, active, file}]` |
| `pad.press` | `bank` de 1 a 8, `pad` de 1 a 8 | `{ok}` |
| `pad.save` | `bank`, `pad`, `cut` (false), `output` (solo socket local) | `{folder, files[], skipped[]}`; rutas solo en el socket local |
| `bank.select` / `bank.step` | `bank` / `step` (+1, -1) | `{ok}` |
| `recorder.get` | ninguno | `{state, elapsed_ms, destination, remaining_s}` |
| `recorder.start` `pause` `resume` `stop` `marker` | ninguno | `{ok}` |
| `recordings.list` | ninguno | volúmenes de almacenamiento, grabadora, grabaciones |
| `shows.list` | ninguno | `[{name, exported_at, firmware, credentials_removed, file, path}]` |
| `show.save` | `include_credentials` (false), `output` (solo socket local) | `{file, path}` |
| `param.list` / `param.get` / `param.set` | `name` [, `value`] | mira más abajo |
| `midi.note` | `channel` de 1 a 16, `note`, `velocity` (100), `duration_ms` (100, máx. 5000) | `{ok}` |
| `app.show` | ninguno | `{ok}`, trae la ventana al frente |
| `sounds.list` | ninguno | `{output, pages: [{page, name, tiles: [{name, mode, volume, playing, gone, file}]}]}`; `file` solo en el socket local |
| `sound.play` | `name` | `{ok}`: pulsa el botón del soundboard llamado `name`; no hace falta ninguna consola |
| `sound.stop` | `name` (sin él, todos los sonidos) | `{ok, stopped}` |
| `events.subscribe` / `events.unsubscribe` | mira Eventos | `{subscribed}` |
| `raw.get` / `raw.set` | `path`, `name` [, `value`], `unsafe: true` | solo socket local |

`channel` es un número (`3`) o un nombre: la etiqueta (`"V1"`), el nombre dado al canal en la página Canales
(`"Alice"`) o lo que reproduce el canal (`"Combo 1"`); las mayúsculas no importan. Un número significa siempre la
posición, aunque a un canal se le haya dado ese número como nombre. Primero se mira la etiqueta; si no coincide con
nada, el nombre dado a un canal y lo que reproduce un canal cuentan juntos: un nombre dado a un canal y reproducido
por otro da por tanto `ambiguous_channel`, como cualquier nombre que coincide con varios canales. Los nombres dados a
los canales se quedan en el PC: nunca se escriben en la consola, y la consola por la que se pregunta decide qué
nombres cuentan (`--console`).

Un **nivel** solo se puede fijar en los faders virtuales. El nivel de un canal físico sigue a su fader
de hardware; escribirlo desde un programa cortó el sonido en una consola real, así que se rechaza.
`raw.set` rechaza también `mixLevelWithAnchor`.

Una escritura en bruto de `channelInputSource` se comprueba como la página Canales comprueba la elección de una
fuente. Sin `unsafe: true` (`--unsafe`), el error dice el motivo cuando la fuente estaría en dos canales a la vez o se
oiría nada más llegar (fader arriba, canal en escucha, un nivel propio en una mezcla, o un fader cuya posición la
consola no indica). Con él, la escritura pasa tal cual: el acceso en bruto nunca quita una fuente de otro canal.

`recorder.start` necesita una grabadora parada, `pause` una que esté grabando, `resume` una en pausa, `stop`
y `marker` una en marcha; cualquier otro caso da `wrong_state` (no es un interruptor que haga lo contrario
de lo que querías). Los comandos de la grabadora pulsan el botón de grabar igual que la consola;
su efecto en una consola real aún no se ha comprobado.

### OBS, la emisión, la red y las mezclas

Estos métodos tratan de la aplicación, no de una consola: no llevan `console`, responden igual con dos consolas y la línea de comandos responde `not_running` cuando la aplicación no está en marcha. `obs.scene`, `obs.transition` y `obs.studio` consultan a OBS por su servidor WebSocket, con la dirección y la contraseña de OBS, Escenas y pads; `obs.state` y el tema `obs` dicen lo que la aplicación sabe de OBS mientras «Controlar OBS» está activado. `streaming.state`, `streaming.start` y `streaming.stop` manejan los destinos de radio de Emisión, Radio como sus teclas. `lan.state`, `lan.share` y `lan.output` son los interruptores de Emisión, Red local, con las mismas comprobaciones. `mixes.list`, `mix.strip`, `mix.create`, `mix.channels`, `mix.effect` y `mix.offer` leen y cambian las mezclas de Emisión, Mezclas, que son los canales virtuales de la página PC; nunca escriben en la consola y ninguno borra una mezcla. Los ejemplos completos están en la [página en inglés](https://github.com/BaptGosse/OpenStentor/blob/main/docs/automation.md).

### Composiciones

Una composición es una lista con nombre de pasos que una sola pulsación ejecuta. `compositions.list` las enumera, `composition.run` toma `id` o `name`, `composition.stop` termina la que corre tras su paso actual y `composition.answer` responde a la pregunta de un paso «Preguntar antes de seguir». El tema `compositions` envía los estados `started`, `step`, `waiting`, `failed`, `done`, `stopped` y `declined`. Línea de comandos: `openstentor composition list`, `composition run Pausa`, `composition stop`.

### Varias consolas

Todos los métodos que afectan a una consola admiten `console`, además de sus propios parámetros: el nombre que muestra
la aplicación (no se distinguen mayúsculas de minúsculas), el número de `consoles.list`, los primeros caracteres (4 como
mínimo) de la clave, o una palabra del nombre que ninguna otra consola tenga (`duo`). `param.set` con `"console": "studio"` es para esa consola, sea cual sea la que muestre la ventana.

Sin `console`, un comando va a la consola que muestra la ventana principal. Con dos consolas conectadas,
lo que no se puede deshacer (los `recorder.*` que escriben, `param.set`, `raw.set`, `realign`) se rechaza
con `ambiguous_console` y la lista de nombres. Un nombre que nadie tiene da `unknown_console`.

Los eventos llevan `console`, el nombre de la consola de la que proceden. `events.subscribe` sigue a la consola
que se muestra: tras un cambio, se envía todo su estado. Con `"console": "studio"` sigue a esa, con
`"console": "*"` a todas.

### Parámetros con nombre

`param.get`/`param.set` dan nombres estables a los valores útiles. `param.list` los enumera:

| Nombre | Tipo | Modificable |
|---|---|---|
| `console.device`, `console.firmware`, `console.show`, `connection.state` | texto | no |
| `recorder.state`, `recorder.elapsed_ms` | texto, entero | no |
| `pads.bank` | entero de 1 a 8 | sí |
| `channel.<n>.label` | texto | no |
| `channel.<n>.mute`, `channel.<n>.listen` | booleano | sí |
| `channel.<n>.level` | número de 0 a 1 | sí, faders virtuales |
| `pad.<bank>.<pad>.name`, `pad.<bank>.<pad>.active` | texto, booleano | no |

`<n>` es un número o un nombre sin punto. Los booleanos aceptan `true`/`false`, `on`/`off`, `1`/`0`.

### Eventos

`events.subscribe` con `topics` (vacío: todo salvo los medidores), `channels` (vacío: todos) y
`meters_hz` (de 1 a 30, por defecto 10) convierte la conexión en un flujo de eventos. Los eventos son
notificaciones `{"jsonrpc":"2.0","method":"event","params":{"topic":...}}`:

| Tema | Campos | Cuándo |
|---|---|---|
| `connection` | `state`, `detail` | cambia el enlace con la consola: `searching`, `connecting`, `resyncing`, `connected`, `demo`, `no_access`, `busy`, `protection_needed`, `unsupported`, `failed` |
| `channel` | el canal completo, como en `channels.list` | mute, escucha, nivel (cambios superiores al 0,4 %) o nombre |
| `pad` | `bank`, `pad`, `name`, `active` | un pad empieza o termina, o cambia de nombre |
| `bank` | `bank` | cambia el banco que se muestra en la consola |
| `recorder` | como `recorder.get` | cambio de estado, y cada segundo mientras se graba |
| `meters` | `channels[9]` y `main`, cada uno `{peak_db, rms_db, clip}` | solo cuando se piden, como máximo `meters_hz` por segundo |

Los medidores proceden de la captura de audio de la consola que hace la aplicación; `watch` sin la
aplicación no puede mostrarlos.

### Códigos de error

La cadena `error.data.code` y el número de JSON-RPC nunca cambian:

`parse_error` -32700, `invalid_request` -32600, `method_not_found` -32601, `invalid_params`
-32602, `internal` -32603, `not_connected` -32000, `unknown_channel` -32001, `ambiguous_channel`
-32002, `unknown_pad` -32003, `unknown_parameter` -32004, `read_only` -32005, `not_allowed`
-32006, `wrong_state` -32007, `timeout` -32008, `too_large` -32009, `unsupported` -32010,
`failed` -32011, `not_running` -32012, `unknown_console` -32013, `ambiguous_console` -32014,
`unknown_sound` -32015.

## Ejemplos

### Shell

```bash
sock="$XDG_RUNTIME_DIR/openstentor.sock"
echo '{"jsonrpc":"2.0","id":1,"method":"channels.list"}' | socat - UNIX-CONNECT:"$sock" | jq '.result[] | select(.muted)'

openstentor channel 3 mute toggle
openstentor --json record status | jq -r .state
openstentor watch --topic recorder | while read -r line; do notify-send "OpenStentor" "$line"; done
```

### Python (solo biblioteca estándar)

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
while True:                       # los eventos llegan como notificaciones
    message = json.loads(oc.file.readline())
    print(message["params"])
```

### OBS

La aplicación sirve ella misma un panel para OBS. En la página OBS activa **Panel en OBS** y pulsa «Copiar»; después, en OBS, abre el menú Paneles, Paneles de navegador personalizados, ponle un nombre al panel, pega la dirección y haz clic en Aplicar. El panel muestra, de arriba abajo, una línea de estado; las escenas, la que está en el aire marcada y, en modo estudio, la vista previa marcada con una tecla Take (una frase las sustituye mientras «Controlar OBS» está desactivado o OBS no está conectado); los pads del banco con sus colores y nombres, y el banco anterior y siguiente; el grabador de la consola (tiempo, iniciar, parar, marcador); y una tecla de silencio para cada canal. Es oscuro como OBS, claro cuando lo pide el sistema, se reconecta solo y suelta un pad mantenido cuando OBS pierde el foco.

En Linux, OBS solo tiene estos paneles con X11. Con Wayland falta el menú: pega la dirección en una ventana del navegador y déjala junto a OBS, la página es la misma. Iniciado con `QT_QPA_PLATFORM=xcb`, OBS usa X11, pero el OBS de Fedora 44 (32.1.1) se cierra entonces al iniciar en cuanto tiene un panel de navegador. El panel se ha probado en el OBS 32.2.0 de sus autores en Ubuntu, con la consola simulada.

El panel es una página aparte, desactivada por defecto (`obs_dock_enabled`). Escucha solo en `127.0.0.1`, diga lo que diga `bridge_listen`, en el puerto 9176 (`obs_dock_port`, visible en modo avanzado). Su dirección es `http://127.0.0.1:9176/dock?key=<secreto>`. El secreto es solo suyo y se guarda en `obs-dock-key` en la carpeta de configuración (legible solo por ti); no es el token de la API ni un teléfono emparejado, y no aparece en ningún registro, informe ni respuesta. La página y su WebSocket (`/dock/ws`) responden 401 sin él. «Nueva dirección» crea un secreto nuevo y corta de inmediato los paneles abiertos, y desactivar el panel también los corta. El panel puede llamar a `state.get`, `channels.list`, `pads.list`, `recorder.get`, `channel.mute`, `pad.press`, `pad.hold`, `bank.select`, `bank.step`, `recorder.start`, `recorder.stop`, `recorder.marker`, `obs.state`, `obs.scene`, `obs.transition` y `obs.studio`, y suscribirse a los temas `connection`, `channel`, `pad`, `bank`, `recorder` y `obs`; todo lo demás es `not_allowed`.

Para hacer un panel propio, carga una página tuya en el mismo menú, servida por ejemplo con `python3 -m http.server --bind 127.0.0.1` (el origen de la página debe ser `localhost`, `127.0.0.1` o figurar en las preferencias). Activa primero el WebSocket y copia el token de `~/.config/openstentor/api-token`:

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

Para iniciar la grabadora de la consola con OBS, en un script de Python de OBS (Herramientas, Scripts):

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

- Lo más sencillo: la acción **System, Open** con `openstentor channel 3 mute toggle`, o
  `openstentor pad press 1 4`. Cada pulsación inicia un comando corto que habla con la
  aplicación en ejecución.
- Con respuesta visual (una tecla que muestra el estado del mute): Bitfocus Companion con una conexión genérica de OSC o
  de WebSocket, usando las direcciones y los mensajes que se indican más abajo.

### Stream Deck y superficies de control (Companion)

`integrations/companion/` contiene un módulo para [Bitfocus Companion](https://bitfocus.io/companion), que convierte un Stream Deck (y otras superficies) en una superficie de control de la consola. Habla con el WebSocket de la aplicación (Ajustes, Control remoto; puerto 9171 y token de `~/.config/openstentor/api-token`). Acciones: silencios, faders virtuales, pads, bancos, grabador, mesa de sonidos, OBS, emisión, uso compartido en red y canales de una mezcla. También hay respuestas, variables y preajustes; lo que la API no ofrece no puede ser una tecla. Detalles: `integrations/companion/README.md`.

## WebSocket

Desactivado por defecto. Se activa en las preferencias (`websocket_enabled`); escucha en
`bridge_listen` (por defecto `127.0.0.1`) y `websocket_port` (por defecto 9171).

- JSON-RPC sobre tramas de texto, con los mismos métodos y eventos que el socket; un mensaje por trama, 64 KiB
  como máximo.
- El **token es obligatorio**: `ws://127.0.0.1:9171/?token=...` o `Authorization: Bearer ...`. Se
  crea una sola vez, y solo tú puedes leerlo, en `~/.config/openstentor/api-token`; borra el archivo y
  reinicia para cambiarlo.
- Una petición con una cabecera `Origin` (una página web) se rechaza salvo que el host sea `localhost`,
  `127.0.0.1` o `[::1]`, o que el origen figure en `websocket_origins`.
- No están disponibles desde la red: `raw.*`, `show.save` con `output` ni las rutas de archivo en las respuestas.

## Mando a distancia desde un teléfono

Una página que sirve la aplicación para un teléfono o una tableta de la misma red, sin nada que instalar. Está desactivada de forma predeterminada: activa «Control remoto desde un teléfono o una tableta» en Ajustes, Control remoto; la página queda entonces en `http://<dirección de este ordenador>:9173/remote`. La vinculación pide el código de 6 cifras de los Ajustes (vale una vez, 10 minutos, 5 intentos) y da un token de 256 bits que el teléfono guarda; el ordenador solo guarda la huella, para 16 dispositivos como máximo, y «Olvidar los dispositivos vinculados» los borra. Un token vinculado solo puede llamar a una lista cerrada de métodos (estado, canales, pads, grabador, emisión). El tráfico es HTTP simple: usa una red de confianza.

## Compartir el sonido en la red local

La mezcla de la consola puede servirse en la red local como flujo HTTP, RTP o VBAN: Emisión, Red local, y los métodos `lan.state`, `lan.share` y `lan.output` de arriba. Véase [local-network.md](https://github.com/BaptGosse/OpenStentor/blob/main/docs/local-network.md).

## OSC

Desactivado por defecto (`osc_enabled`), UDP en `bridge_listen` y `osc_port` (por defecto 9172). Direcciones:

| Dirección | Argumentos | Efecto |
|---|---|---|
| `/openstentor/channel/<n>/mute` | 1 o 0 (`i`, `T`, `F`) | silenciar, dejar de silenciar |
| `/openstentor/channel/<n>/listen` | 1 o 0 | activar o desactivar la escucha |
| `/openstentor/channel/<n>/level` | decimal de 0 a 1 | nivel del fader virtual |
| `/openstentor/pad/<bank>/<pad>` | ninguno, o distinto de cero | pulsar un pad (un 0 de soltado se ignora) |
| `/openstentor/bank` | entero de 1 a 8 | seleccionar el banco |
| `/openstentor/bank/next`, `/openstentor/bank/previous` | ninguno | avanzar o retroceder |
| `/openstentor/recorder/start`, `pause`, `resume`, `stop`, `marker` | ninguno | grabadora |
| `/openstentor/show/save` | ninguno | guardar el show |
| `/openstentor/sync` | ninguno | devolver todos los valores al remitente |
| `/openstentor/console/<name>/…` | como arriba | las mismas direcciones para una consola concreta, por ejemplo `/openstentor/console/studio/channel/1/mute` |

`<name>` es el nombre de la consola en minúsculas con `-` entre sus palabras, su número, o el
principio de su clave. Las direcciones sin él son para la consola que se muestra, salvo las de la grabadora, que
lo necesitan cuando hay varias consolas conectadas.

La respuesta de estado va a `osc_feedback` (`host:port`) o, si está vacío, a todos los remitentes del último minuto
(como máximo 8): `/openstentor/channel/<n>/mute|listen` (`i`), `/level` (`f`),
`/openstentor/pad/<bank>/<pad>/active` (`i`), `/openstentor/bank` (`i`),
`/openstentor/recorder/state` (`s`) y `/elapsed` (`i`, ms), `/openstentor/connection` (`s`).
Un comando rechazado recibe como respuesta `/openstentor/error` y un texto. Se aceptan los bundles.

## MIDI

La consola es un dispositivo MIDI USB compatible con la clase estándar («RODECaster Pro II MIDI 1»). OpenStentor usa
directamente el archivo de dispositivo MIDI en bruto de ALSA `/dev/snd/midiC<card>D0`, que encuentra mediante
`/proc/asound/cards`: sin biblioteca, sin cabeceras de ALSA al compilar, sin `unsafe`, sin nada que instalar,
y vuelve a encontrar la consola después de desconectarla. (Se consideró un enlace con el crate `midir`:
necesita las cabeceras de desarrollo de ALSA y `pkg-config` para compilar.) El archivo de dispositivo debe
poder leerlo tu usuario, lo cual ocurre en una sesión de escritorio; el puerto solo lo puede usar un programa
a la vez, así que `openstentor midi monitor` y las asignaciones se excluyen entre sí.

`openstentor midi monitor` imprime lo que envía la consola: configura el disparador MIDI de un pad en la consola
(o en la página Pads) para que envíe una nota, púlsalo y lee el canal y el número. Después añade las asignaciones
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

Un disparador es `note_on`, `note_off`, `control_change` o `program_change` con el `number` y,
opcionalmente, el `channel` (de 1 a 16) y el `value` (velocidad o valor del controlador). `api` ejecuta cualquier
comando de este documento. `shell` inicia `program` con `args` **sin shell** (es decir, sin
comillas, sin `&&`, sin tuberías: escribe un script y llámalo), con el mensaje en
`OPENSTENTOR_MIDI_KIND`, `_CHANNEL`, `_NUMBER` y `_VALUE`; se ejecutan como máximo 8 programas a la vez.
Con varias consolas, una asignación actúa sobre la consola de la que vino su mensaje; `console`, un nombre o una
clave junto a `trigger`, la envía a otra, y `source`, la clave entera de una consola, hace que responda solo a esa
consola. Los programas `shell` reciben el nombre en
`OPENSTENTOR_CONSOLE`. `midi.note` envía notas a la consola, que solo hace
algo si está configurada para reaccionar a la entrada MIDI. Una asignación que pulsa un pad o envía una nota no vuelve a
ejecutarse antes de 0,4 segundos, para que la respuesta de la consola no la inicie sin fin.

### Hacer algo en este PC

Tres acciones más actúan sobre el PC y no sobre la consola. Las escribe la página Pads (más abajo) y se pueden escribir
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

- `sound` reproduce un archivo con el programa que reproduce las previsualizaciones de la biblioteca (`pw-play` en
  Linux, `afplay` en macOS, el propio OpenStentor en Windows). `output` es el nombre de un nodo del sistema de sonido,
  tal como lo da `pw-dump`, y si falta es la salida habitual: solo Linux. `volume` va de 0 a 100 (100 si falta), solo
  Linux y macOS. `mode` es `toggle` (el valor por defecto: una pulsación lo arranca, la siguiente lo detiene),
  `one_shot` (cada pulsación lo reproduce desde el principio hasta el final) o `hold` (suena mientras se mantiene el
  pad: el pad tiene que enviar también su liberación, lo que una nota hace con un note off y un controlador con
  cualquier valor distinto del de la pulsación, o con 0 cuando el disparador no tiene `value`; también se detiene cuando
  la consola desaparece). Varios sonidos suenan a la vez, dieciséis como máximo. Un archivo que el reproductor no sabe leer (un MP3, por
  ejemplo) se convierte una vez con `ffmpeg` y la copia se guarda en la carpeta de caché.
- `keys` pulsa un atajo: los modificadores `Ctrl`, `Alt`, `Shift` y `Super`, luego una sola tecla, como `F5`, `Space`,
  `Page Down` o una letra. El escritorio tiene que permitirlo, véase más abajo.
- `stop_sounds` detiene todos los sonidos que lanzaron las asignaciones. La misma acción está en la lista del editor de
  Ajustes, Asignaciones MIDI, como «Detener todos los sonidos de este PC».

El sonido sale del PC, no de la consola. Para llevarlo al stream, da a `output` el nodo de un canal de la consola (la
página PC los lista): llega entonces a la mezcla por el fader que lleva ese canal.

En Linux, pulsar teclas pasa por el portal RemoteDesktop (`org.freedesktop.portal.RemoteDesktop`), que ofrecen GNOME y
KDE: OpenStentor pide solo el teclado, con `persist_mode` 2 (hasta que se revoque), y guarda el token de restauración
en `keyboard-token` en la carpeta de estado, para que el escritorio pregunte una sola vez. Luego envía los símbolos de
las teclas con `NotifyKeyboardKeysym`, los modificadores primero y soltados al final. No se pulsa nada antes de que la
persona haya elegido «Permitir pulsar teclas» en el editor del pad. Si se retiró el permiso, el escritorio puede
preguntar una vez al pulsar; si se rechaza, o nadie responde en 20 segundos, el token se olvida y el pad vuelve a ofrecer
«Permitir pulsar teclas». Un atajo que no se puede pulsar en un segundo se descarta, para que no vaya a otra ventana.
Solo tú puedes leer el token.
En Windows y macOS, y en un escritorio sin ese portal, `keys` no hace nada y la página Pads lo dice.

Nada de esto funciona mientras OpenStentor no esté en marcha: las asignaciones las ejecuta la aplicación, que tiene que
estar en marcha, en segundo plano cuando la ventana está cerrada (Ajustes, Segundo plano, «Seguir ejecutándose en
segundo plano»).

### Desde un pad

En el editor de un pad con disparador MIDI, «En este PC» elige lo que hace el pad aquí: nada, reproducir un sonido,
pulsar un atajo de teclado, ejecutar un comando o una acción de OpenStentor. La elección es una asignación de esta
misma lista: el editor busca la asignación cuyo disparador responde al mensaje del pad (el canal y el número de la
nota o del controlador del pad; para un pad que no tiene mensaje propio, el controlador de 0 a 63 en el canal 1,
numerado como el pad) y la crea, la cambia o la quita. Aparece en Ajustes, Asignaciones MIDI, donde se puede renombrar
o borrar, y un sonido o un atajo se guarda allí tal como está. La asignación lleva la clave de la consola en `source`.
En los argumentos de un comando, el que tiene espacios va entre comillas rectas.

Elegir algo nunca activa «Ejecutar las asignaciones»: mientras está desactivado, el pad dice que no hace nada y cuántas
asignaciones más se ejecutarían, con una tecla para activarlo. Una elección incompleta deja lo que hacía el pad, y la
página dice qué es. «Nada» quita la asignación, y la página permite deshacerlo. También aparece cualquier otra
asignación que ejecute una pulsación o una liberación del pad: la que es solo para este pad se puede quitar ahí; la que
vale para cualquier canal, cualquier valor de un controlador o, con varias consolas, cualquier consola, solo se cambia
en Ajustes.

Cuando dos pads envían el mismo mensaje, o un pad el de la tecla de grabación (controlador 17 en el canal 1, 1 y luego
0), el editor lo dice y ofrece el número más bajo que nada más envía.
Usarlo escribe `padTriggerCustom` y `padTriggerControl` de ese pad con la misma escritura que las filas «Mensaje
propio» y «Controlador». La asignación de un pad sigue a su mensaje cuando cambia en el editor, salvo que otro pad envíe
el antiguo o el nuevo, o que el nuevo ya tenga una asignación: entonces se queda en el mensaje antiguo, y la página lo
dice con una tecla para quitarla.

### Escenas de OBS desde un pad

Un pad puede cambiar la escena de OBS Studio, o iniciar y detener su grabación o su emisión. OpenStentor habla con el servidor WebSocket de OBS 28 y posteriores (Herramientas, Ajustes del servidor WebSocket; puerto 4455). En el editor de un pad, «Controlar OBS» ofrece «Cambiar la escena de OBS» y el inicio o la detención de la grabación y la emisión; las asignaciones son `obs_scene`, `obs_recording` y `obs_streaming`. La contraseña se guarda en OBS, Escenas y pads, en un archivo que solo tú puedes leer, y nunca llega a un registro. Un problema se dice una sola vez, y todo funciona solo mientras OpenStentor está en marcha.

### Llevar un programa con OBS

La pestaña Escenas y pads de la página OBS convierte la consola en un pequeño mezclador de vídeo: «Controlar OBS» mantiene una conexión que sigue las escenas, el modo estudio, la grabación, la emisión y las entradas de audio. Los pads de vídeo de la consola pueden controlar OBS, y un banco de pads puede servir de selector de escenas (asignaciones `obs_switch` y `obs_take`, transición con corte o fundido). El tally enciende los pads en rojo para la escena en el aire y en verde para la vista previa. Otras acciones: `obs_source`, `obs_mute`, `obs_replay`, `obs_screenshot`, `obs_virtual_cam`; un fader virtual puede seguir el volumen de una entrada de -100 a +26 dB. Cada petición está en la [página en inglés](https://github.com/BaptGosse/OpenStentor/blob/main/docs/automation.md).

## El soundboard de este PC

La página Pads tiene dos lados, «En la consola» y «En este PC». El segundo es un tablero de botones que reproducen
sonidos de la biblioteca en este PC: tantos botones como quieras, en páginas a las que pones nombre. Un botón tiene un
nombre, un color, un sonido, un volumen y una manera de actuar: Alternar (una pulsación lo reproduce, otra lo
detiene), Un disparo (cada pulsación lo reproduce desde el principio) o Mantener (suena mientras lo mantienes
pulsado). Un botón que suena muestra por dónde va y se detiene cuando lo pulsas de nuevo; Esc, la tecla «Detener todos
los sonidos» y el atajo global del mismo nombre lo detienen todo. Los archivos se añaden soltándolos en el tablero,
desde la biblioteca o desde un pad de sonido («Añadir al soundboard» en su menú, cuando el sonido está en la
biblioteca con el mismo nombre). Los botones se mueven arrastrándolos, o con Ctrl y las flechas. Un sonido cuyo
archivo ya no está se marca como «Falta» y se le puede dar otro.

La salida se elige una vez para el tablero: la salida habitual del sistema, o un canal de la consola, que lleva el
sonido al stream por el fader de ese canal. No se escribe nada en la consola. El tablero se guarda en
`soundboard.json` de la carpeta de datos, escrito en un archivo temporal y luego renombrado. Lleva una `version`; solo
un archivo ausente es un tablero vacío, un archivo que no se puede leer se deja como está, y un archivo con una
versión más alta que la que escribe este programa se muestra hasta donde se puede leer y nunca se sobrescribe, para
que no se pierda nada de lo que guardó una versión más reciente.

Un botón puede reproducirse mediante:

- un clic o un toque en la página;
- un pad de la consola: en el editor del botón, «Reproducido por un pad de la consola» lista los pads disparadores
  MIDI, y la elección es la asignación de Ajustes, Asignaciones MIDI, que responde al mensaje del pad (véase Desde un
  pad), que el botón mantiene al día cuando cambian su sonido, su volumen, su modo o la salida. El botón solo toca esa
  asignación mientras sea exactamente el sonido que el botón puso en ella: si entretanto el pad hace otra cosa, o si
  la asignación se quitó en Ajustes, el botón suelta el pad y dice qué hace ahora el pad. Elegir un pad «ya
  configurado» sustituye su acción, nombra la acción que se va y ofrece «Deshacer». El botón recuerda la consola de su
  pad, de modo que una segunda consola nunca recibe el mismo número; un pad pertenece a un solo botón; un botón
  Mantener en un pad que no envía la liberación lo dice: el sonido sonaría hasta el final;
- un atajo de teclado global, en modo avanzado: el botón aparece entonces en Ajustes, Atajos de teclado, como
  «Reproducir NAME en el soundboard», con el comando que hace lo mismo. Elige de nuevo las teclas para que el
  escritorio lo pida;
- la línea de comandos y la API local: `openstentor sound play NAME`, `sound.play` con `name`. Un nombre desconocido
  es `unknown_sound`, un nombre que comparten dos botones es `invalid_params`, un sonido que ya no está es `failed`, y
  cuando la aplicación no está en marcha `sound play` es `not_running`, como los demás comandos que la necesitan. Un
  botón que suena mientras se mantiene pulsado suena hasta el final cuando se pide así. Por la red (WebSocket, OSC),
  los errores nunca llevan la ruta de un archivo: un sonido que ya no está se indica solo por el nombre de su botón.

Un sonido que se detuvo (Esc, una liberación, `sound.stop`, quitar el botón) mientras su archivo aún se estaba
convirtiendo no arranca cuando termina la conversión. Suenan a la vez 16 sonidos como máximo. Un sonido nunca arranca
solo al abrir la aplicación ni tras una importación: solo lo arranca una pulsación, un pad, un atajo o un comando. En
modo demostración no se oye nada.

## Escritorio: notificaciones, atajos de teclado y área de notificación

Estas tres cosas viven en la aplicación, no en un programa aparte, y solo actúan mediante los comandos de arriba, con las
mismas salvaguardas: no se escribe en la consola nada que la línea de comandos no pudiera escribir.

### Notificaciones

Ajustes, Notificaciones tiene un interruptor para cada una. Todas están activadas salvo la última.

| Notificación | Cuándo | Botón |
|---|---|---|
| Consola perdida durante una grabación | una consola que estaba grabando deja de responder | |
| Espacio de grabación casi lleno | quedan menos de 15 minutos de grabación, una vez por grabación | |
| Grabación terminada | una grabación termina: se dice su duración | Copiarla: abre la página Grabaciones en la grabación más reciente, la copia no se inicia |
| Copia o exportación larga terminada | la operación tardó más de 20 segundos y la ventana no está en primer plano | |
| Consola de vuelta | la consola responde de nuevo después de haber desaparecido | |

Las reglas: mientras una grabación está en curso, solo hablan las dos primeras. No se dice nada de lo que acabas de
hacer en la ventana (una grabación terminada o una copia acabada mientras la ventana está en primer plano se queda en
silencio), y un solo suceso da una sola notificación. Una consola que solo se vuelve a leer tras un tropiezo no está
«ausente».

Linux y los BSD usan el servicio del escritorio, `org.freedesktop.Notifications`, al que responden GNOME, KDE y los
demás escritorios y al que un Flatpak puede llamar (su manifiesto lo permite). Windows muestra un toast hecho por
PowerShell, con el nombre OpenStentor, y macOS usa `osascript`; por ahora ninguno de los dos muestra un botón. Cuando
el sistema lo rechaza, el mensaje se queda en la ventana.

### Atajos de teclado globales

Ajustes, Atajos de teclado indica lo que hace cada atajo:

| Acción | Línea de comandos |
|---|---|
| Iniciar o detener la grabación | `openstentor record toggle` |
| Añadir un marcador | `openstentor record marker` |
| Silenciar todo (emergencia); una segunda pulsación reactiva los canales que había silenciado | `openstentor mute-all toggle` |
| Silenciar o reactivar el canal 1 a 9 | `openstentor channel N mute toggle` |
| Pulsar el pad 1 a 8 del banco mostrado | `openstentor pad shown N` |
| Escuchar el canal 1 a 6 | `openstentor channel N listen toggle` |

Silenciar todo recuerda, para cada consola, los canales que silencia. Mientras algunos sigan silenciados, la siguiente
pulsación reactiva esos y nada más: un canal que silenciaste tú sigue silenciado, y uno que has abierto desde entonces
no se vuelve a silenciar. Si silenciaste tú todos los canales, una pulsación no hace nada. El comando no tiene esa
memoria: cuando todos los canales están silenciados, `mute-all toggle` los reactiva todos.

Al principio no hay ninguna tecla definida, y OpenStentor nunca elige una. Donde el escritorio ofrece el portal
GlobalShortcuts (GNOME 48 y posteriores, KDE, en Wayland y a menudo en X11), el botón «Elegir las teclas» registra los
atajos y el escritorio muestra su propio diálogo, donde eliges cada tecla. El escritorio las conserva y, una vez
elegidas, se registran de nuevo en cada inicio. Pulsar una tecla es una sola acción, aunque la ventana tenga el foco y
también la oiga: la misma acción oída dos veces en menos de 0,4 s se ejecuta una sola vez, y una tecla mantenida
pulsada actúa una sola vez. Cuando el portal se reinicia, los atajos se registran de nuevo; cuando el escritorio los
cierra, la ventana y los ajustes lo dicen.

En Windows, macOS y en los escritorios sin el portal, OpenStentor todavía no define ningún atajo por sí mismo. La página
lo dice y da el comando exacto de cada acción con un botón Copiar: asócialo en los ajustes de teclado de tu sistema. Con
un Flatpak, el comando es `flatpak run --command=openstentor io.github.baptgosse.OpenStentor ...`.

### El icono del área de notificación

Mientras la aplicación se queda en segundo plano (Ajustes, Segundo plano), su icono es un disco rojo durante una
grabación, naranja cuando todos los canales están silenciados y gris cuando una consola está ausente; su información
emergente lo dice en tu idioma. Su menú contiene el estado, Iniciar grabación o Detener la grabación, Silenciar todo o
Reactivar los canales, Añadir un marcador, Mostrar OpenStentor y Salir.

GNOME no dibuja ningún icono de ese tipo sin su extensión «AppIndicator and KStatusNotifierItem Support». Cuando no
encuentra ninguna, Ajustes lo dice, y cerrar la ventana cierra la aplicación en lugar de esconderla en un área de
notificación que nunca aparece.

Para las imágenes, `OPENSTENTOR_DESKTOP_STATE` acepta palabras en modo demo: `shortcuts-bound` (teclas de ejemplo),
`shortcuts-none` (sin portal), `shortcuts-failed`, `notifications-none`; los estados `tray-gnome` y `tray-ok` de Ajustes
llegan con `--state`. Una demostración nunca envía una notificación al escritorio ni registra nunca un atajo en él.

## Preferencias

| Clave | Valor por defecto | Significado |
|---|---|---|
| `api_socket` | `true` | el socket local (y la instancia única) |
| `bridge_listen` | `"127.0.0.1"` | dirección de los puentes WebSocket y OSC |
| `websocket_enabled`, `websocket_port` | `false`, `9171` | puente WebSocket |
| `websocket_origins` | `[]` | orígenes de páginas web permitidos además de localhost |
| `osc_enabled`, `osc_port`, `osc_feedback` | `false`, `9172`, `""` | puente OSC |
| `midi_enabled`, `midi_bindings` | `false`, `[]` | asignaciones MIDI |
| `keep_in_background`, `start_hidden` | `false`, `false` | cerrar la ventana mantiene la aplicación en ejecución (icono en el área de notificación, Linux); abrir sin ventana |
| `notify_lost`, `notify_full`, `notify_ended`, `notify_copied`, `notify_back` | `true` las cuatro primeras, `false` | las cinco notificaciones |
| `shortcuts_chosen` | `false` | los atajos globales se eligieron una vez: se pregunta por ellos al portal en cada inicio |
| `physical_level`, `restore`, `board_import`, `unused_files` | `false` | comportamientos en pruebas, mira más abajo |

La página Ajustes de la aplicación edita todos estos valores, los aplica al instante (sin reiniciar),
muestra el token a petición, lo copia o lo sustituye, y tiene un editor de asignaciones MIDI con
un botón «Aprender» que lee el disparador al pulsar un pad. `physical_level` (por defecto `false`) activa
el comportamiento en pruebas que fija el nivel de los canales físicos; cortó el
sonido en una consola real, así que déjalo desactivado salvo que ayudes a probarlo. `restore` permite volver a escribir
en la consola un show guardado, `board_import` permite que un archivo de tablero sustituya los pads y `unused_files` permite borrar sonidos
de la consola. Los tres solo se han probado en una consola simulada: guarda tu show en
la propia consola antes de activar cualquiera de ellos.

Un puente que no puede iniciarse (puerto ocupado, dirección incorrecta) se notifica en la terminal y la
aplicación sigue funcionando.

## Seguridad

- El socket se crea en tu carpeta de ejecución con el modo 0600, y se comprueba el identificador de usuario de cada
  proceso que se conecta, así que solo tus propios programas pueden usarlo. Por lo tanto, cualquier programa que se ejecute como
  tú puede controlar la consola: esa es la finalidad de la interfaz.
- Los sockets obsoletos que deja un fallo se sustituyen; un socket que responde nunca se sustituye.
- Los puentes de red están **desactivados por defecto** y limitados a localhost. Si pones `bridge_listen` en
  otra dirección, el WebSocket sigue necesitando su token y OSC no tiene ninguna autenticación:
  cualquiera que pueda llegar al puerto UDP puede pulsar tus pads. Usa OSC solo en una red de confianza.
- Los comandos de shell solo proceden de las asignaciones de tu propio archivo de preferencias. Ningún método de ninguna
  interfaz, local o de red, puede crear, cambiar ni ejecutar uno.
- El acceso de desarrollador (`raw.*`) necesita el socket local y un `unsafe: true` explícito (`--unsafe`).
  Las credenciales (Wi-Fi, cuentas) nunca forman parte de las respuestas normales; un show guardado las omite
  salvo que pidas `include_credentials`.
- Las peticiones tienen un tamaño limitado y los clientes lentos se desconectan; no hay límite de frecuencia, así que no des
  el token a un programa en el que no confíes.
- El panel para OBS está desactivado por defecto y escucha solo en `127.0.0.1`. Su dirección lleva un secreto propio, distinto del token de la API y de los teléfonos emparejados: la página y su WebSocket rechazan un secreto ausente o incorrecto (401), un `Host` distinto de `127.0.0.1:<puerto>` o `localhost:<puerto>` y un `Origin` distinto del suyo (403), y solo alcanzan los métodos y temas indicados arriba en OBS. Quien tenga la dirección puede pulsar tus pads y las teclas del panel desde este ordenador: no la compartas. «Nueva dirección» la sustituye y corta los paneles abiertos.
