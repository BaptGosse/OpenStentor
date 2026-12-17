# Автоматизация и удалённое управление

Любым элементом управления консоли можно управлять из скриптов, причём одновременно из нескольких программ.
С консолью говорит только один процесс: приложение. Пока оно работает, командная строка и все
остальные программы идут через его **локальный сокет**; когда оно не запущено, командная строка открывает
консоль сама. Те же команды доступны, если их включить, по **WebSocket** и
**OSC**, а триггеры **MIDI** на пэдах консоли могут запускать любую из них.

- Версия интерфейса: **1** (`api.version`). Она меняется, только когда что-то удаляется или
  меняет смысл; новые методы и новые поля могут появиться в любой момент, поэтому клиенты должны игнорировать
  незнакомые поля.
- Команды используют понятные имена: канал задаётся числом от 1 до 9 или названием, пэд задаётся банком и
  номером пэда, начиная с 1. Прямые пути к дереву состояния консоли никогда не нужны.

## Командная строка

```
openstentor                              # открывает приложение (повторный запуск показывает первое окно)
openstentor info | channels | pads | recordings
openstentor channel 3 mute [on|off|toggle]      # канал 3 или V1, V2, "Combo 1"...
openstentor channel 3 unmute
openstentor channel 2 listen [on|off|toggle]    # только физические каналы
openstentor channel V2 level 80%                # только виртуальные фейдеры (7–9); 0.8 тоже подходит
openstentor mute-all [on|off|toggle]            # все каналы сразу, на случай аварии
openstentor pad press BANK PAD
openstentor pad shown PAD                       # пэд банка, который консоль показывает сейчас
openstentor pad save BANK PAD [--cut] [--output DIR]   # сохраняет звук пэда на этот компьютер
openstentor bank select N | next | previous
openstentor record start|pause|resume|stop|toggle|marker|status
openstentor show list | save [--include-credentials] [--output DIR]   # (также: save-show)
openstentor param list | get NAME | set NAME VALUE
openstentor watch [--topic T]... [--channel C]... [--meters [HZ]]
openstentor midi devices | monitor | note CHANNEL NOTE [--velocity V] [--duration MS]
openstentor consoles                                    # все консоли с именами, которые принимает --console
openstentor raise
openstentor raw get|set PATH NAME [VALUE] --unsafe     # только для разработчиков
openstentor raw watch                                   # каждое изменение свойства (консоль самой себе)
openstentor realign                                     # показывает, какие уровни не совпадают с фейдером
openstentor completions bash|zsh|fish|elvish|powershell
openstentor man                                         # страница руководства в стандартный вывод
```

`--console NAME|KEY` выбирает консоль, когда подключено несколько, см. [Несколько
консолей](#several-consoles). `--json` печатает результат любой команды в виде JSON, `--demo` использует имитируемую консоль (`--demo duo` имитирует RØDECaster Duo, `--demo pro-ii` или просто `--demo` имитирует Pro II) (и
демонстрационный сокет приложения, если запущено демонстрационное приложение). Повторите `--demo`, чтобы имитировать несколько
консолей сразу: `--demo pro-ii --demo duo`. Коды завершения: 0 успех, 1 сбой, 2 неверное
использование. `--page PAGE`, `--screenshot FILE` и `--theme light|dark|system` по-прежнему действуют на приложение
без команды. `--demo` и `--screenshot` дают светлую тему, если не указан `--theme`, какой бы ни была тема компьютера.

Установить автодополнение и страницу руководства можно, например, так:

```
openstentor completions bash > ~/.local/share/bash-completion/completions/openstentor
openstentor man > ~/.local/share/man/man1/openstentor.1
```

`set PATH NAME VALUE` теперь записывается как `raw set PATH NAME VALUE --unsafe`, а прежний вывод `watch`
теперь у `raw watch`; `watch` печатает понятные события, описанные ниже.

## Локальный сокет

`$XDG_RUNTIME_DIR/openstentor.sock` (`openstentor-demo.sock` для `--demo`, `openstentor-demo-duo.sock` для `--demo duo`, для нескольких имена соединяются; `OPENSTENTOR_SOCKET`
переопределяет путь). JSON-RPC 2.0, одно сообщение JSON на строку, UTF-8. Строки ограничены 64 КиБ.
Клиент, который читает слишком медленно (отстаёт на 256 сообщений) или присылает слишком длинную строку, отключается.
Запросы без `id` считаются уведомлениями, и ответа на них нет.

```
-> {"jsonrpc":"2.0","id":1,"method":"channel.mute","params":{"channel":3,"muted":true}}
<- {"jsonrpc":"2.0","id":1,"result":{"ok":true}}
-> {"jsonrpc":"2.0","id":2,"method":"channel.mute","params":{"channel":42,"muted":true}}
<- {"jsonrpc":"2.0","id":2,"error":{"code":-32001,"message":"channel 42 does not exist; channels are numbered 1 to 9","data":{"code":"unknown_channel"}}}
```

Записи ставятся в очередь для консоли, и ответ приходит сразу; чтобы увидеть результат, который консоль подтверждает
через несколько миллисекунд, прочитайте состояние (или подпишитесь на события). Пакетные запросы
не поддерживаются.

### Методы

| Метод | Параметры | Результат |
|---|---|---|
| `api.version` | нет | `{api_version, app, app_version}` |
| `consoles.list` | нет | `[{number, name, model, state, shown}]`, на локальном сокете добавляется `key` |
| `state.get` | нет | подключение, консоль, `channels[]`, текущий банк пэдов, рекордер |
| `channels.list` | нет | `[{channel, label, name, virtual, muted, listening, level}]` |
| `channel.mute` | `channel`, `muted` | `{ok}` |
| `channel.listen` | `channel`, `on` (физические каналы) | `{ok}` |
| `channel.level` | `channel`, `level` от 0 до 1 (только виртуальные фейдеры) | `{ok}` |
| `pads.list` | нет | `[{bank, pad, kind, name, active, file}]` |
| `pad.press` | `bank` от 1 до 8, `pad` от 1 до 8 | `{ok}` |
| `pad.save` | `bank`, `pad`, `cut` (false), `output` (только локальный сокет) | `{folder, files[], skipped[]}`; пути только на локальном сокете |
| `bank.select` / `bank.step` | `bank` / `step` (+1, -1) | `{ok}` |
| `recorder.get` | нет | `{state, elapsed_ms, destination, remaining_s}` |
| `recorder.start` `pause` `resume` `stop` `marker` | нет | `{ok}` |
| `recordings.list` | нет | тома хранилища, рекордер, записи |
| `shows.list` | нет | `[{name, exported_at, firmware, credentials_removed, file, path}]` |
| `show.save` | `include_credentials` (false), `output` (только локальный сокет) | `{file, path}` |
| `param.list` / `param.get` / `param.set` | `name` [, `value`] | см. ниже |
| `midi.note` | `channel` от 1 до 16, `note`, `velocity` (100), `duration_ms` (100, максимум 5000) | `{ok}` |
| `app.show` | нет | `{ok}`, выводит окно на передний план |
| `events.subscribe` / `events.unsubscribe` | см. раздел «События» | `{subscribed}` |
| `raw.get` / `raw.set` | `path`, `name` [, `value`], `unsafe: true` | только локальный сокет |

`channel` — это число (`3`) или имя: метка (`"V1"`) или то, что играет на канале (`"Combo 1"`);
регистр не важен. Если метка ничему не соответствует, имя, данное каналу, и то, что играет на канале, учитываются вместе: имя, данное одному каналу и играемое на другом, тоже даёт ошибку `ambiguous_channel`, как и любое имя, подходящее нескольким каналам.

**Уровень** можно задавать только у виртуальных фейдеров. Уровень физического канала следует за его аппаратным
фейдером; запись уровня из программы, как выяснилось, обрывала звук на настоящей консоли, поэтому она запрещена.
`raw.set` тоже отказывается менять `mixLevelWithAnchor`.

Для `recorder.start` рекордер должен простаивать, для `pause` идти запись, для `resume` быть на паузе, для `stop`
и `marker` работать; в любом другом случае ответ `wrong_state` (это не переключатель, который делает
обратное тому, что вы имели в виду). Команды рекордера нажимают кнопку записи так же, как это делает консоль;
их действие на настоящей консоли пока не проверено.

### Несколько консолей

Каждый метод, который касается консоли, помимо своих параметров принимает `console`: имя, которое показывает
приложение (регистр не важен), номер из `consoles.list`, первые символы (не меньше 4) ключа
или слово из имени, которого нет у других консолей (`duo`). `param.set` с `"console": "studio"` относится именно к ней, что бы ни показывало окно.

Без `console` команда идёт на ту консоль, которую показывает главное окно. Если подключены две консоли,
то всё, что нельзя отменить (`recorder.*` с записью, `param.set`, `raw.set`, `realign`), отклоняется
с ошибкой `ambiguous_console` и списком имён. Имя, которого ни у кого нет, даёт `unknown_console`.

События содержат `console`, имя консоли, от которой они пришли. `events.subscribe` следует за показанной
консолью: после переключения отправляется всё её состояние. С `"console": "studio"` он следует за этой консолью,
а с `"console": "*"` за всеми.

### Именованные параметры

`param.get`/`param.set` дают устойчивые имена полезным значениям. `param.list` перечисляет их:

| Имя | Тип | Запись |
|---|---|---|
| `console.device`, `console.firmware`, `console.show`, `connection.state` | текст | нет |
| `recorder.state`, `recorder.elapsed_ms` | текст, целое число | нет |
| `pads.bank` | целое число от 1 до 8 | да |
| `channel.<n>.label` | текст | нет |
| `channel.<n>.mute`, `channel.<n>.listen` | логическое значение | да |
| `channel.<n>.level` | число от 0 до 1 | да, виртуальные фейдеры |
| `pad.<bank>.<pad>.name`, `pad.<bank>.<pad>.active` | текст, логическое значение | нет |

`<n>` — это число или имя без точки. Логические значения принимаются в виде `true`/`false`, `on`/`off`, `1`/`0`.

### События

`events.subscribe` с `topics` (пусто: всё, кроме индикаторов уровня), `channels` (пусто: все) и
`meters_hz` (от 1 до 30, по умолчанию 10) превращает соединение в поток событий. События приходят
уведомлениями `{"jsonrpc":"2.0","method":"event","params":{"topic":...}}`:

| Тема | Поля | Когда |
|---|---|---|
| `connection` | `state`, `detail` | меняется связь с консолью: `searching`, `connecting`, `resyncing`, `connected`, `demo`, `no_access`, `busy`, `protection_needed`, `unsupported`, `failed` |
| `channel` | весь канал, как в `channels.list` | мьют, прослушивание, уровень (изменения больше 0,4 %) или имя |
| `pad` | `bank`, `pad`, `name`, `active` | пэд запускается, останавливается или переименовывается |
| `bank` | `bank` | меняется банк, показанный на консоли |
| `recorder` | как у `recorder.get` | смена состояния, а во время записи ещё и каждую секунду |
| `meters` | `channels[9]` и `main`, у каждого `{peak_db, rms_db, clip}` | только по запросу, не чаще `meters_hz` раз в секунду |

Индикаторы уровня берутся из звука консоли, который захватывает приложение; `watch` без
приложения их показать не может.

### Коды ошибок

Строка `error.data.code` и номер JSON-RPC никогда не меняются:

`parse_error` -32700, `invalid_request` -32600,
`method_not_found` -32601, `invalid_params` -32602, `internal` -32603,
`not_connected` -32000, `unknown_channel` -32001,
`ambiguous_channel` -32002, `unknown_pad` -32003,
`unknown_parameter` -32004, `read_only` -32005, `not_allowed` -32006,
`wrong_state` -32007, `timeout` -32008, `too_large` -32009,
`unsupported` -32010, `failed` -32011, `not_running` -32012,
`unknown_console` -32013, `ambiguous_console` -32014.

## Примеры

### Оболочка

```bash
sock="$XDG_RUNTIME_DIR/openstentor.sock"
echo '{"jsonrpc":"2.0","id":1,"method":"channels.list"}' | socat - UNIX-CONNECT:"$sock" | jq '.result[] | select(.muted)'

openstentor channel 3 mute toggle
openstentor --json record status | jq -r .state
openstentor watch --topic recorder | while read -r line; do notify-send "OpenStentor" "$line"; done
```

### Python (только стандартная библиотека)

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
while True:                       # события приходят как уведомления
    message = json.loads(oc.file.readline())
    print(message["params"])
```

### OBS

Браузерная панель (View, Docks, Custom Browser Docks), которая загружает эту страницу из локального файла, отдаваемого командой
`python3 -m http.server --bind 127.0.0.1` (источником страницы должен быть `localhost`, `127.0.0.1` или
адрес из списка в настройках). Сначала включите WebSocket и скопируйте токен из
`~/.config/openstentor/api-token`:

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

Запустить рекордер консоли из OBS можно скриптом Python для OBS (Tools, Scripts):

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

- Проще всего: действие **System, Open** с командой `openstentor channel 3 mute toggle` или
  `openstentor pad press 1 4`. Каждое нажатие запускает короткую команду, которая обращается к работающему
  приложению.
- С обратной связью (клавиша, показывающая состояние мьюта): Bitfocus Companion с обычным подключением OSC или
  WebSocket, по адресам и сообщениям, описанным ниже.

## WebSocket

По умолчанию выключен. Включите его в настройках (`websocket_enabled`); он слушает
`bridge_listen` (по умолчанию `127.0.0.1`) и `websocket_port` (по умолчанию 9171).

- JSON-RPC в текстовых кадрах, те же методы и события, что и у сокета; одно сообщение на кадр, не более
  64 КиБ.
- **Токен обязателен**: `ws://127.0.0.1:9171/?token=...` или `Authorization: Bearer ...`. Он
  создаётся один раз, читать его можете только вы, лежит в `~/.config/openstentor/api-token`; чтобы сменить его, удалите файл и
  перезапустите.
- Запрос с заголовком `Origin` (веб-страница) отклоняется, если узел не `localhost`,
  `127.0.0.1` или `[::1]` и источника нет в `websocket_origins`.
- Из сети недоступны: `raw.*`, `show.save` с `output`, пути к файлам в ответах.

## OSC

По умолчанию выключен (`osc_enabled`), UDP на `bridge_listen` и `osc_port` (по умолчанию 9172). Адреса:

| Адрес | Аргументы | Действие |
|---|---|---|
| `/openstentor/channel/<n>/mute` | 1 или 0 (`i`, `T`, `F`) | включить или выключить мьют |
| `/openstentor/channel/<n>/listen` | 1 или 0 | включить или выключить прослушивание |
| `/openstentor/channel/<n>/level` | число с плавающей запятой от 0 до 1 | уровень виртуального фейдера |
| `/openstentor/pad/<bank>/<pad>` | нет или не ноль | нажать пэд (отпускание, то есть 0, игнорируется) |
| `/openstentor/bank` | целое число от 1 до 8 | выбрать банк |
| `/openstentor/bank/next`, `/openstentor/bank/previous` | нет | шаг |
| `/openstentor/recorder/start`, `pause`, `resume`, `stop`, `marker` | нет | рекордер |
| `/openstentor/show/save` | нет | сохранить шоу |
| `/openstentor/sync` | нет | отправить отправителю все значения обратно |
| `/openstentor/console/<name>/…` | как выше | те же адреса для одной консоли, например `/openstentor/console/studio/channel/1/mute` |

`<name>` — это имя консоли строчными буквами, со знаком `-` между словами, её номер или
начало её ключа. Адреса без него относятся к показанной консоли, кроме рекордера: ему он
нужен, когда подключено несколько консолей.

Обратная связь идёт на `osc_feedback` (`host:port`) или, если он пуст, всем отправителям за последнюю минуту
(не более 8): `/openstentor/channel/<n>/mute|listen` (`i`), `/level` (`f`),
`/openstentor/pad/<bank>/<pad>/active` (`i`), `/openstentor/bank` (`i`),
`/openstentor/recorder/state` (`s`) и `/elapsed` (`i`, мс), `/openstentor/connection` (`s`).
На отклонённую команду приходит ответ `/openstentor/error` с текстом. Пакеты (bundles) принимаются.

## MIDI

Консоль — это USB-устройство MIDI, соответствующее классу («RODECaster Pro II MIDI 1»). OpenStentor использует
файл устройства ALSA raw MIDI `/dev/snd/midiC<card>D0` напрямую, находя его через
`/proc/asound/cards`: без библиотек, без заголовочных файлов ALSA при сборке, без `unsafe`, ничего не нужно устанавливать,
и после отключения консоль находится снова. (Привязка к крейту `midir` рассматривалась:
для её сборки нужны заголовочные файлы разработки ALSA и `pkg-config`.) Файл устройства должен
читаться вами, что верно для сеанса рабочего стола; порт может использовать одна программа
за раз, поэтому `openstentor midi monitor` и привязки исключают друг друга.

`openstentor midi monitor` печатает то, что отправляет консоль: задайте MIDI-триггер пэда на консоли
(или на странице Pads) так, чтобы он отправлял ноту, нажмите его и прочитайте канал и номер. Затем добавьте привязки
в `~/.config/openstentor/preferences.json`:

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

Триггер — это `note_on`, `note_off`, `control_change` или `program_change` с `number` и,
по желанию, с `channel` (от 1 до 16) и `value` (скорость нажатия или значение контроллера). `api` выполняет любую
команду из этого документа. `shell` запускает `program` с `args` **без оболочки** (то есть без
кавычек, без `&&`, без конвейеров: напишите скрипт и вызовите его), передавая сообщение в переменных
`OPENSTENTOR_MIDI_KIND`, `_CHANNEL`, `_NUMBER` и `_VALUE`; одновременно работают не более 8 программ.
Если консолей несколько, привязка действует на ту консоль, от которой пришло сообщение; ключ `console`, то есть имя или
ключ рядом с `trigger`, направляет её на другую. Программы `shell` получают имя в
`OPENSTENTOR_CONSOLE`. `midi.note` отправляет ноты консоли, и это даёт
эффект, только если консоль настроена реагировать на входящий MIDI.

## Рабочий стол: уведомления, сочетания клавиш и область уведомлений

Эти три возможности живут в самом приложении, а не в отдельной программе, и действуют только через команды выше, с теми
же защитами: на консоль не записывается ничего, чего не могла бы записать командная строка.

### Уведомления

В разделе Настройки, Уведомления у каждого уведомления есть свой переключатель. Все включены, кроме последнего.

| Уведомление | Когда | Кнопка |
|---|---|---|
| Консоль пропала во время записи | консоль, которая вела запись, перестаёт отвечать | |
| Место для записи почти кончилось | осталось меньше 15 минут записи, один раз за запись | |
| Запись закончена | запись заканчивается: сообщается её длительность | Копировать: открывает страницу Записи на самой новой записи, копирование не запускается |
| Долгое копирование или экспорт готово | операция длилась больше 20 секунд, а окно не на переднем плане | |
| Консоль снова на связи | консоль снова отвечает после того, как пропала | |

Правила: пока идёт запись, говорят только первые два. О том, что вы только что сделали в окне, ничего не сообщается
(закончившаяся запись или завершённое копирование, пока окно на переднем плане, остаются без звука), и одно событие даёт
одно уведомление. Консоль, которую просто прочли заново после сбоя, не считается «пропавшей».

Linux и BSD используют службу рабочего стола `org.freedesktop.Notifications`, на которую отвечают GNOME, KDE и другие
рабочие столы и которую может вызывать Flatpak (его манифест это разрешает). Windows показывает toast, созданный
PowerShell, под именем OpenStentor, а macOS использует `osascript`; кнопки пока нет ни там, ни там. Если система
отказывает, сообщение остаётся в окне.

### Глобальные сочетания клавиш

В разделе Настройки, Сочетания клавиш перечислено, что делает каждое сочетание:

| Действие | Командная строка |
|---|---|
| Начать или остановить запись | `openstentor record toggle` |
| Добавить маркер | `openstentor record marker` |
| Заглушить всё (аварийно); второе нажатие снова включает каналы, которые оно заглушило | `openstentor mute-all toggle` |
| Заглушить или включить канал с 1 по 9 | `openstentor channel N mute toggle` |
| Нажать пэд с 1 по 8 показанного банка | `openstentor pad shown N` |
| Прослушать канал с 1 по 6 | `openstentor channel N listen toggle` |

«Заглушить всё» запоминает для каждой консоли каналы, которые заглушает. Пока хотя бы часть из них заглушена,
следующее нажатие включает только их и больше ничего: канал, который вы заглушили сами, остаётся заглушённым, а тот,
который вы с тех пор открыли, снова не заглушается. Если вы сами заглушили все каналы, нажатие ничего не делает. У
команды такой памяти нет: когда заглушены все каналы, `mute-all toggle` включает их все.

Сначала ни одна клавиша не задана, и OpenStentor никогда не выбирает их сам. Там, где рабочий стол предлагает портал
GlobalShortcuts (GNOME 48 и новее, KDE, в Wayland и часто в X11), кнопка «Выбрать клавиши» регистрирует сочетания, а
рабочий стол показывает собственное окно, в котором вы выбираете каждую клавишу. Рабочий стол их запоминает, и после
выбора они регистрируются заново при каждом запуске. Нажатие клавиши считается одним действием, даже если окно в
фокусе и слышит его тоже: одно и то же действие, услышанное дважды за 0,4 с, выполняется один раз, и удерживаемая
клавиша срабатывает один раз. Когда портал запускается заново, сочетания регистрируются снова; когда рабочий стол их
отключает, об этом говорят окно и настройки.

В Windows, macOS и на рабочих столах без портала OpenStentor пока сам не задаёт никаких сочетаний. Страница говорит об
этом и показывает точную команду каждого действия с кнопкой Копировать: привяжите её в настройках клавиатуры вашей
системы. Для Flatpak команда такая: `flatpak run --command=openstentor io.github.baptgosse.OpenStentor ...`.

### Значок в области уведомлений

Пока приложение остаётся в фоне (Настройки, Фоновая работа), его значок — красный диск во время записи, оранжевый,
когда все каналы заглушены, и серый, когда консоль пропала; подсказка к нему говорит об этом на вашем языке. В его
меню: состояние, Начать запись или Остановить запись, Заглушить всё или Включить каналы обратно, Добавить маркер,
Показать OpenStentor и Выйти.

GNOME не рисует такой значок без своего расширения «AppIndicator and KStatusNotifierItem Support». Если оно не найдено,
Настройки сообщают об этом, а закрытие окна завершает приложение, вместо того чтобы прятать его в области уведомлений,
которая так и не появится.

Для картинок `OPENSTENTOR_DESKTOP_STATE` принимает в демонстрационном режиме слова: `shortcuts-bound` (примерные
клавиши), `shortcuts-none` (нет портала), `shortcuts-failed`, `notifications-none`; состояния `tray-gnome` и `tray-ok`
в Настройках задаются через `--state`. Демонстрация никогда не отправляет уведомлений рабочему столу и никогда не
регистрирует в нём сочетаний.

## Настройки

| Ключ | По умолчанию | Значение |
|---|---|---|
| `api_socket` | `true` | локальный сокет (и единственный экземпляр) |
| `bridge_listen` | `"127.0.0.1"` | адрес мостов WebSocket и OSC |
| `websocket_enabled`, `websocket_port` | `false`, `9171` | мост WebSocket |
| `websocket_origins` | `[]` | источники веб-страниц, которым разрешён доступ, кроме localhost |
| `osc_enabled`, `osc_port`, `osc_feedback` | `false`, `9172`, `""` | мост OSC |
| `midi_enabled`, `midi_bindings` | `false`, `[]` | привязки MIDI |
| `keep_in_background`, `start_hidden` | `false`, `false` | после закрытия окна приложение продолжает работать (значок в области уведомлений, Linux); запуск без окна |
| `notify_lost`, `notify_full`, `notify_ended`, `notify_copied`, `notify_back` | `true` для первых четырёх, `false` | пять уведомлений |
| `shortcuts_chosen` | `false` | глобальные сочетания клавиш однажды выбраны: при каждом запуске о них спрашивают портал |
| `physical_level`, `restore`, `board_import`, `unused_files` | `false` | поведение на стадии проверки, см. ниже |

Страница «Настройки» приложения редактирует все эти параметры и применяет их сразу, без перезапуска,
показывает токен по запросу, копирует или заменяет его, а ещё содержит редактор привязок MIDI
с кнопкой «Запомнить», которая считывает триггер по нажатию пэда. `physical_level` (по умолчанию `false`) включает
проверяемое поведение, при котором задаётся уровень физических каналов; как выяснилось, оно обрывало
звук на настоящей консоли, поэтому оставьте его выключенным, если вы не помогаете его проверять. `restore` позволяет записать обратно сохранённое
шоу, `board_import` позволяет заменить пэды файлом панели, а `unused_files` позволяет удалять звуки
с консоли. Все три пробовали только на имитируемой консоли: прежде чем включить любой из них, сохраните своё шоу
на самой консоли.

Мост, который не удалось запустить (порт занят, неверный адрес), отмечается в терминале, и
приложение продолжает работать.

## Безопасность

- Сокет создаётся в вашей папке времени выполнения с правами 0600, и у каждого
  подключающегося процесса проверяется идентификатор пользователя, так что пользоваться им могут только ваши собственные программы. Поэтому любая программа, запущенная
  от вашего имени, может управлять консолью: в этом смысл интерфейса.
- Устаревшие сокеты после сбоя заменяются; сокет, который отвечает, никогда не заменяется.
- Сетевые мосты **по умолчанию выключены** и привязаны к localhost. Если вы зададите в `bridge_listen`
  другой адрес, WebSocket по-прежнему потребует токен, а у OSC нет никакой аутентификации:
  любой, кто может достучаться до порта UDP, сможет нажимать ваши пэды. Держите OSC в доверенной сети.
- Команды оболочки берутся только из привязок в вашем собственном файле настроек. Ни один метод ни одного
  интерфейса, локального или сетевого, не может создать, изменить или запустить такую команду.
- Доступ для разработчиков (`raw.*`) требует локального сокета и явного `unsafe: true` (`--unsafe`).
  Учётные данные (Wi-Fi, аккаунты) никогда не входят в обычные ответы; сохранённое шоу их не включает,
  если вы не запросили `include_credentials`.
- Размер запросов ограничен, а медленные клиенты отключаются; ограничения частоты нет, поэтому не давайте
  токен программе, которой вы не доверяете.
