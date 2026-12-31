# 自动化与远程控制

调音台的每一项控制都可以用脚本操作，而且多个程序可以同时使用。
只有一个进程和调音台通信，就是这个应用。它运行时，命令行和其他所有程序都通过它的**本地套接字**（local socket）工作；它没有运行时，命令行自己打开调音台。开启之后，同样的命令也可以通过 **WebSocket** 和 **OSC** 使用，调音台上的 **MIDI** 音效垫触发器也可以启动其中任何一个。

- 接口版本：**1**（`api.version`）。只有在删除了某项功能或改变了它的含义时，这个版本号才会变；新的方法和新的字段随时可能出现，所以客户端必须忽略自己不认识的字段。
- 命令使用人能看懂的名称：通道是 1 到 9 的数字或一个名称，音效垫由组号和音效垫号表示，都从 1 开始数。永远不需要直接使用调音台状态树里的原始路径。

## 命令行

```
openstentor                              # 打开应用（再次启动会显示已有的窗口）
openstentor info | channels | pads | recordings
openstentor channel 3 mute [on|off|toggle]      # 通道 3，也可以写 V1、V2、"Combo 1"，或者你给它起的名字
openstentor channel Alice mute                  # 你在“通道”页面起名为 Alice 的通道
openstentor channel 3 unmute
openstentor channel 2 listen [on|off|toggle]    # 仅限物理通道
openstentor channel V2 level 80%                # 仅限虚拟推子（7 到 9）；写 0.8 也可以
openstentor mute-all [on|off|toggle]            # 一次静音所有通道，用于紧急情况
openstentor pad press BANK PAD
openstentor pad shown PAD                       # 当前调音台显示的那一组里的一个音效垫
openstentor pad save BANK PAD [--cut] [--output DIR]   # 把音效垫的声音保存到这台电脑
openstentor sound play NAME                     # 这台电脑的音效板上的一个音效键，不区分大小写
openstentor sound stop [NAME]                   # 一个音效键，或这台电脑的所有声音
openstentor sound list                          # 所有音效键，按页列出
openstentor bank select N | next | previous
openstentor record start|pause|resume|stop|toggle|marker|status
openstentor show list | save [--include-credentials] [--output DIR]   # （也可以写：save-show）
openstentor param list | get NAME | set NAME VALUE
openstentor watch [--topic T]... [--channel C]... [--meters [HZ]]
openstentor midi devices | monitor | note CHANNEL NOTE [--velocity V] [--duration MS]
openstentor consoles                                    # 所有调音台，以及 --console 接受的名称
openstentor raise
openstentor raw get|set PATH NAME [VALUE] --unsafe     # 仅供开发者使用
openstentor raw watch                                   # 每一次属性变化（调音台发给自己的）
openstentor realign                                     # 指出哪些电平与推子位置不一致
openstentor completions bash|zsh|fish|elvish|powershell
openstentor man                                         # 把手册页写到标准输出
```

连接了多台调音台时，用 `--console NAME|KEY` 选择其中一台，见[多台调音台](#several-consoles)。`--json` 把任何命令的结果以 JSON 输出；`--demo` 使用模拟的调音台（`--demo duo` 是模拟的 RØDECaster Duo，`--demo pro-ii` 或者单独一个 `--demo` 是 Pro II）（如果有演示模式的应用在运行，也包括这个应用的演示套接字）。重复写 `--demo` 可以同时模拟多台调音台：`--demo pro-ii --demo duo`。退出码：0 表示成功，1 表示失败，2 表示用法有误。`--page PAGE`、`--screenshot FILE` 和 `--theme light|dark|system` 在不带命令时仍然作用于应用本身。不带 `--theme` 时，`--demo` 和 `--screenshot` 一律使用浅色主题，不管电脑本身设置如何。

安装补全脚本和手册页，例如：

```
openstentor completions bash > ~/.local/share/bash-completion/completions/openstentor
openstentor man > ~/.local/share/man/man1/openstentor.1
```

`set PATH NAME VALUE` 现在是 `raw set PATH NAME VALUE --unsafe`，旧的 `watch` 输出现在是 `raw watch`；`watch` 现在输出下面这些人能看懂的事件。

## 本地套接字

`$XDG_RUNTIME_DIR/openstentor.sock`（`--demo` 用 `openstentor-demo.sock`，`--demo duo` 用 `openstentor-demo-duo.sock`，同时模拟多台时把名称连起来；`OPENSTENTOR_SOCKET` 可以改写这个路径）。协议是 JSON-RPC 2.0，每行一条 JSON 消息，UTF-8 编码。每行最长 64 KiB。读取太慢（落后 256 条消息）或者发送了超长行的客户端会被断开。没有 `id` 的请求是通知，不会得到回答。

```
-> {"jsonrpc":"2.0","id":1,"method":"channel.mute","params":{"channel":3,"muted":true}}
<- {"jsonrpc":"2.0","id":1,"result":{"ok":true}}
-> {"jsonrpc":"2.0","id":2,"method":"channel.mute","params":{"channel":42,"muted":true}}
<- {"jsonrpc":"2.0","id":2,"error":{"code":-32001,"message":"channel 42 does not exist; channels are numbered 1 to 9","data":{"code":"unknown_channel"}}}
```

写入的内容会排队发给调音台，并且立即得到回答；要看到效果，请读取状态（或者订阅事件），调音台会在几毫秒后确认。不支持批量请求。

### 方法

| 方法 | 参数 | 结果 |
|---|---|---|
| `api.version` | 无 | `{api_version, app, app_version}`；在本地套接字上还有 `program`（作出应答的那个副本）和 `folder`（它存放文件的位置） |
| `consoles.list` | 无 | `[{number, name, model, state, shown}]`，在本地套接字上还带有 `key` |
| `state.get` | 无 | 连接状态、调音台、`channels[]`、当前音效垫组、录音器 |
| `channels.list` | 无 | `[{channel, label, name, title?, virtual, muted, listening, level}]`; `title` 是给通道起的名字，没有名字时不出现 |
| `channel.mute` | `channel`、`muted` | `{ok}` |
| `channel.listen` | `channel`、`on`（物理通道） | `{ok}` |
| `channel.level` | `channel`、`level`，0 到 1（仅限虚拟推子） | `{ok}` |
| `pads.list` | 无 | `[{bank, pad, kind, name, active, file}]` |
| `pad.press` | `bank` 1 到 8、`pad` 1 到 8 | `{ok}` |
| `pad.save` | `bank`、`pad`、`cut`（false）、`output`（仅限本地套接字） | `{folder, files[], skipped[]}`；路径仅在本地套接字上提供 |
| `bank.select` / `bank.step` | `bank` / `step`（+1、-1） | `{ok}` |
| `recorder.get` | 无 | `{state, elapsed_ms, destination, remaining_s}` |
| `recorder.start` `pause` `resume` `stop` `marker` | 无 | `{ok}` |
| `recordings.list` | 无 | 存储卷、录音器、录音 |
| `shows.list` | 无 | `[{name, exported_at, firmware, credentials_removed, file, path}]` |
| `show.save` | `include_credentials`（false）、`output`（仅限本地套接字） | `{file, path}` |
| `param.list` / `param.get` / `param.set` | `name` [, `value`] | 见下文 |
| `midi.note` | `channel` 1 到 16、`note`、`velocity`（100）、`duration_ms`（100，最大 5000） | `{ok}` |
| `app.show` | 无 | `{ok}`，把窗口提到前面 |
| `sounds.list` | 无 | `{output, pages: [{page, name, tiles: [{name, mode, volume, playing, gone, file}]}]}`；`file` 仅在本地套接字上 |
| `sound.play` | `name` | `{ok}`：按下名为 `name` 的音效键；不需要调音台 |
| `sound.stop` | `name`（不带则停止所有声音） | `{ok, stopped}` |
| `events.subscribe` / `events.unsubscribe` | 见“事件”一节 | `{subscribed}` |
| `raw.get` / `raw.set` | `path`、`name` [, `value`]、`unsafe: true` | 仅限本地套接字 |

`channel` 是一个数字（`3`）或一个名称：标签（`"V1"`）、你在“通道”页面给通道起的名字（`"Alice"`），或者这个通道播放的内容（`"Combo 1"`），不区分大小写。数字始终表示位置，即使某个通道的名字恰好是这个数字。先看标签；标签没有匹配项时，给通道起的名字和通道播放的内容一并参与匹配：所以一个名字若是某个通道的自定义名字、同时又是另一个通道播放的内容，也会返回 `ambiguous_channel`，和对应多个通道的名称一样。给通道起的名字留在电脑上：它们从不写入调音台，而且由被询问的那台调音台决定哪些名字有效（`--console`）。

**电平**只能在虚拟推子上设置。物理通道的电平跟随它的硬件推子；在真实的调音台上，由程序写入物理通道的电平曾导致声音被切断，所以这个操作会被拒绝。`raw.set` 同样拒绝 `mixLevelWithAnchor`。

对 `channelInputSource` 的原始写入，会按“通道”页面检查音源选择的方式来检查。没有 `unsafe: true`（`--unsafe`）时，如果该音源会同时出现在两个通道上，或者一到达就会被听到（推子是推上去的、通道处于监听模式、某个混音中有它自己的电平，或者调音台没有告知推子的位置），错误信息会说明原因。带上它，写入就原样通过：原始访问从不把音源从另一个通道上拿走。

`recorder.start` 要求录音器处于空闲状态，`pause` 要求正在录音，`resume` 要求已暂停，`stop` 和 `marker` 要求正在运行；其他情况都会返回 `wrong_state`（它不是一个开关，不会去做和你本意相反的事）。录音器的命令模拟的是调音台上按下录音键的动作；它们在真实调音台上的效果还没有验证过。

### OBS、直播、网络和混音

这些方法针对应用本身，而不是某台调音台：它们不带 `console`，连接两台调音台时回答相同，应用没有运行时命令行回答 `not_running`。`obs.scene`、`obs.transition` 和 `obs.studio` 通过 OBS 的 WebSocket 服务器向 OBS 发出请求，使用“OBS”页“场景和音效垫”标签页里的地址和密码；`obs.state` 和主题 `obs` 在“控制 OBS”打开期间说明应用所知道的 OBS 状态。`streaming.state`、`streaming.start` 和 `streaming.stop` 像“电台”标签页的按键一样控制电台目标。`lan.state`、`lan.share` 和 `lan.output` 是“本地网络”标签页的开关，检查也相同。`mixes.list`、`mix.strip`、`mix.create`、`mix.channels`、`mix.effect` 和 `mix.offer` 读取和修改“混音”标签页的混音，也就是“电脑”页的虚拟通道；它们从不写入调音台，也没有一个会删除混音。完整的示例见[英文页面](https://github.com/BaptGosse/OpenStentor/blob/main/docs/automation.md)。

### 组合

组合是一串有名字的步骤，按一下就能运行。`compositions.list` 列出它们，`composition.run` 接受 `id` 或 `name`，`composition.stop` 在当前步骤之后结束正在运行的组合，`composition.answer` 回答“继续前先询问”步骤提出的问题。主题 `compositions` 发送 `started`、`step`、`waiting`、`failed`、`done`、`stopped` 和 `declined` 这些状态。命令行：`openstentor composition list`、`composition run Pause`、`composition stop`。

### 多台调音台

每个涉及某台调音台的方法，除了自己的参数之外，还接受 `console`：可以是应用里显示的名称（不区分大小写）、`consoles.list` 里的编号、密钥（key）的前几个字符（至少 4 个），或者名称里其他调音台没有的某个词（比如 `duo`）。`param.set` 带上 `"console": "studio"`，就只作用于那一台，不管窗口当前显示的是哪一台。

没有 `console` 时，命令会发给主窗口当前显示的那台调音台。连着两台调音台时，无法撤销的操作（会写入的 `recorder.*`、`param.set`、`raw.set`、`realign`）会被拒绝，返回 `ambiguous_console` 和名称列表。没有任何调音台叫这个名字，则返回 `unknown_console`。

事件带有 `console`，即它来自的那台调音台的名称。`events.subscribe` 跟随当前显示的调音台：切换之后，会发送它的完整状态。带上 `"console": "studio"` 就跟随那一台，带上 `"console": "*"` 则跟随所有的调音台。

### 命名参数

`param.get`/`param.set` 为那些有用的值提供了稳定的名称。`param.list` 会把它们列出来：

| 名称 | 类型 | 可写 |
|---|---|---|
| `console.device`、`console.firmware`、`console.show`、`connection.state` | 文本 | 否 |
| `recorder.state`、`recorder.elapsed_ms` | 文本、整数 | 否 |
| `pads.bank` | 整数 1 到 8 | 是 |
| `channel.<n>.label` | 文本 | 否 |
| `channel.<n>.mute`、`channel.<n>.listen` | 布尔值 | 是 |
| `channel.<n>.level` | 数字 0 到 1 | 是，仅限虚拟推子 |
| `pad.<bank>.<pad>.name`、`pad.<bank>.<pad>.active` | 文本、布尔值 | 否 |

`<n>` 是一个数字，或者一个不含点号的名称。布尔值接受 `true`/`false`、`on`/`off`、`1`/`0`。

### 事件

`events.subscribe` 带上 `topics`（留空：除电平表之外的全部）、`channels`（留空：全部）和 `meters_hz`（1 到 30，默认 10），就会把这个连接变成事件流。事件是这样的通知：`{"jsonrpc":"2.0","method":"event","params":{"topic":...}}`：

| 主题 | 字段 | 何时发出 |
|---|---|---|
| `connection` | `state`、`detail` | 与调音台的连接发生变化：`searching`、`connecting`、`resyncing`、`connected`、`demo`、`no_access`、`busy`、`protection_needed`、`unsupported`、`failed` |
| `channel` | 完整的通道信息，和 `channels.list` 里的一样 | 静音、监听、电平（变化超过 0.4 %）或名称发生变化 |
| `pad` | `bank`、`pad`、`name`、`active` | 一个音效垫开始或停止播放，或者被重命名 |
| `bank` | `bank` | 调音台上显示的音效垫组发生变化 |
| `recorder` | 与 `recorder.get` 相同 | 状态变化时，以及录音期间每秒一次 |
| `meters` | `channels[9]` 和 `main`，每项都是 `{peak_db, rms_db, clip}` | 只在被请求时发出，每秒最多 `meters_hz` 次 |

电平数据来自应用对调音台音频的采集；没有应用时，`watch` 无法显示电平。

### 错误码

`error.data.code` 字符串和 JSON-RPC 数字永远不会变：

`parse_error` -32700、`invalid_request` -32600、`method_not_found` -32601、`invalid_params` -32602、`internal` -32603、`not_connected` -32000、`unknown_channel` -32001、`ambiguous_channel` -32002、`unknown_pad` -32003、`unknown_parameter` -32004、`read_only` -32005、`not_allowed` -32006、`wrong_state` -32007、`timeout` -32008、`too_large` -32009、`unsupported` -32010、`failed` -32011、`not_running` -32012、`unknown_console` -32013、`ambiguous_console` -32014、`unknown_sound` -32015。

## 示例

### Shell

```bash
sock="$XDG_RUNTIME_DIR/openstentor.sock"
echo '{"jsonrpc":"2.0","id":1,"method":"channels.list"}' | socat - UNIX-CONNECT:"$sock" | jq '.result[] | select(.muted)'

openstentor channel 3 mute toggle
openstentor --json record status | jq -r .state
openstentor watch --topic recorder | while read -r line; do notify-send "OpenStentor" "$line"; done
```

### Python（只用标准库）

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
while True:                       # 事件以通知的形式到达
    message = json.loads(oc.file.readline())
    print(message["params"])
```

### OBS

应用自己提供一个给 OBS 用的停靠窗口。在 OBS 页面打开 **OBS 停靠窗口**，按“复制”，然后在 OBS 里打开“停靠窗口”菜单，选“自定义浏览器停靠窗口”，给它起个名字，粘贴地址，点击“应用”。停靠窗口从上到下显示：一行状态；场景（正在播出的有标记，工作室模式下预览也有标记，并有一个 Take 键；当“控制 OBS”关闭或 OBS 未连接时，用一句话代替场景）；当前音效垫组的音效垫，带颜色和名称，以及上一组、下一组；调音台的录音机（时间、开始、停止、标记）；以及每个通道的静音键。它和 OBS 一样默认是深色，系统要求时是浅色，会自动重新连接，并在 OBS 失去焦点时松开按住的音效垫。

在 Linux 上，OBS 只有在 X11 下才有这种停靠窗口。在 Wayland 下没有这个菜单：请把地址粘贴到浏览器窗口里，放在 OBS 旁边，页面是一样的。用 `QT_QPA_PLATFORM=xcb` 启动的 OBS 会使用 X11，但 Fedora 44 的 OBS（32.1.1）只要有浏览器停靠窗口，启动时就会退出。停靠窗口在 OBS 作者为 Ubuntu 提供的 32.2.0 里试过，用的是模拟调音台。

停靠窗口是单独的一个页面，默认关闭（`obs_dock_enabled`）。无论 `bridge_listen` 怎么设，它只监听 `127.0.0.1`，端口 9176（`obs_dock_port`，高级模式下可见）。它的地址是 `http://127.0.0.1:9176/dock?key=<密钥>`。这个密钥是它自己的，保存在配置文件夹的 `obs-dock-key` 里（只有你能读）；它既不是 API 令牌，也不是已配对的手机，也不会出现在任何日志、报告或回答里。没有它时，页面和它的 WebSocket（`/dock/ws`）回答 401。“新地址”会生成新密钥并立刻断开已打开的停靠窗口，关闭停靠窗口也会断开它们。停靠窗口可以调用 `state.get`、`channels.list`、`pads.list`、`recorder.get`、`channel.mute`、`pad.press`、`pad.hold`、`bank.select`、`bank.step`、`recorder.start`、`recorder.stop`、`recorder.marker`、`obs.state`、`obs.scene`、`obs.transition` 和 `obs.studio`，并订阅主题 `connection`、`channel`、`pad`、`bank`、`recorder` 和 `obs`；其余一律是 `not_allowed`。

要做自己的停靠窗口，就在同一个菜单里加载你自己的页面，比如用 `python3 -m http.server --bind 127.0.0.1` 提供（页面的来源必须是 `localhost`、`127.0.0.1`，或者已列在偏好设置里）。先打开 WebSocket，再从 `~/.config/openstentor/api-token` 复制令牌：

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

用 OBS 来启动调音台的录音器，写成 OBS 的 Python 脚本（“工具”，“脚本”）：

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

- 最简单的办法：用 **System, Open** 动作，执行 `openstentor channel 3 mute toggle` 或 `openstentor pad press 1 4`。每按一次，就会启动一条很短的命令，去和正在运行的应用通信。
- 如果需要反馈（让按键显示静音状态）：用 Bitfocus Companion，建立一个通用的 OSC 或 WebSocket 连接，使用下面的地址和消息。

### Stream Deck 和控制面板（Companion）

`integrations/companion/` 里有一个 [Bitfocus Companion](https://bitfocus.io/companion) 模块，可以把 Stream Deck（以及其他控制面板）变成调音台的控制面板。它连接应用的 WebSocket（设置，远程控制；端口 9171，令牌在 `~/.config/openstentor/api-token`）。动作：静音、虚拟推子、音效垫、组、录音机、音效板、OBS、直播、网络共享和混音里的通道。另外还有反馈、变量和预设；API 没有提供的内容不能做成按键。详情见 `integrations/companion/README.md`。

## WebSocket

默认关闭。在偏好设置里打开它（`websocket_enabled`）；它监听 `bridge_listen`（默认 `127.0.0.1`）和 `websocket_port`（默认 9171）。

- 在文本帧上跑 JSON-RPC，方法和事件与套接字相同；每帧一条消息，最大 64 KiB。
- **必须使用令牌**：`ws://127.0.0.1:9171/?token=...` 或者 `Authorization: Bearer ...`。令牌只创建一次，只有你自己能读取，保存在 `~/.config/openstentor/api-token`；要更换令牌，删掉这个文件并重启。
- 带有 `Origin` 请求头的请求（来自网页）会被拒绝，除非主机是 `localhost`、`127.0.0.1` 或 `[::1]`，或者这个来源列在 `websocket_origins` 里。
- 不能通过网络使用的有：`raw.*`、带 `output` 的 `show.save`，以及回答中的文件路径。

## 用手机远程控制

应用为同一网络里的手机或平板提供的一个页面，不需要安装任何东西。默认关闭：在“设置”的“远程控制”里打开“用手机或平板远程控制”；页面随后位于 `http://<这台电脑的地址>:9173/remote`。配对需要设置里显示的 6 位代码（只能用一次，10 分钟内有效，最多试 5 次），并给手机一个 256 位的令牌；电脑只保存它的指纹，最多 16 台设备，“忘记已配对的设备”会把它们清除。已配对的令牌只能调用一份固定的方法列表（状态、通道、音效垫、录音机、直播）。流量是普通的 HTTP：请使用你信任的网络。

## 在局域网里共享声音

调音台的混音可以在局域网里作为 HTTP、RTP 或 VBAN 流提供：“广播”页的“本地网络”标签页，以及上面的 `lan.state`、`lan.share` 和 `lan.output` 方法。见 [local-network.md](https://github.com/BaptGosse/OpenStentor/blob/main/docs/local-network.md)。

## OSC

默认关闭（`osc_enabled`），在 `bridge_listen` 和 `osc_port`（默认 9172）上使用 UDP。地址如下：

| 地址 | 参数 | 作用 |
|---|---|---|
| `/openstentor/channel/<n>/mute` | 1 或 0（`i`、`T`、`F`） | 静音、取消静音 |
| `/openstentor/channel/<n>/listen` | 1 或 0 | 打开或关闭监听 |
| `/openstentor/channel/<n>/level` | 浮点数 0 到 1 | 虚拟推子的电平 |
| `/openstentor/pad/<bank>/<pad>` | 无，或非零 | 按下一个音效垫（值为 0 的松开会被忽略） |
| `/openstentor/bank` | 整数 1 到 8 | 选择音效垫组 |
| `/openstentor/bank/next`、`/openstentor/bank/previous` | 无 | 切换到下一组或上一组 |
| `/openstentor/recorder/start`、`pause`、`resume`、`stop`、`marker` | 无 | 录音器 |
| `/openstentor/show/save` | 无 | 保存 Show |
| `/openstentor/sync` | 无 | 把每一个值都回送给发送者 |
| `/openstentor/console/<name>/…` | 同上 | 针对某一台调音台的同一组地址，例如 `/openstentor/console/studio/channel/1/mute` |

`<name>` 是调音台的名称，改成小写，词与词之间用 `-` 连接；也可以用它的编号，或者它的密钥的开头部分。不带它的地址作用于当前显示的那台调音台，录音器除外：连着多台调音台时，录音器必须带上它。

反馈会发到 `osc_feedback`（`host:port`）；如果它为空，就发给最近一分钟内的每个发送者（最多 8 个）：`/openstentor/channel/<n>/mute|listen`（`i`）、`/level`（`f`）、`/openstentor/pad/<bank>/<pad>/active`（`i`）、`/openstentor/bank`（`i`）、`/openstentor/recorder/state`（`s`）和 `/elapsed`（`i`，毫秒）、`/openstentor/connection`（`s`）。被拒绝的命令会得到 `/openstentor/error` 和一段文字作为回答。接受 bundle。

## MIDI

调音台是一个符合 class-compliant 规范的 USB MIDI 设备（“RODECaster Pro II MIDI 1”）。OpenStentor 直接使用 ALSA 的原始 MIDI 设备文件 `/dev/snd/midiC<card>D0`，并通过 `/proc/asound/cards` 找到它：不用任何库，构建时不需要 ALSA 头文件，没有 `unsafe`，也不用安装任何东西，调音台拔掉后再插上，它还能重新找到。（曾经考虑过使用 `midir` crate 的绑定：构建它需要 ALSA 开发头文件和 `pkg-config`。）这个设备文件必须是你能读取的，桌面会话里就是这样；这个端口同一时间只能被一个程序使用，所以 `openstentor midi monitor` 和绑定不能同时使用。

`openstentor midi monitor` 会打印调音台发出的内容：在调音台上（或者在 Pads 页面里）把某个音效垫的 MIDI 触发器设为发送一个音符，按下它，然后读出通道和编号。接着把绑定添加到 `~/.config/openstentor/preferences.json`：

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

触发器是 `note_on`、`note_off`、`control_change` 或 `program_change`，带有 `number`，还可以带 `channel`（1 到 16）和 `value`（力度或控制器的值）。`api` 运行本文档里的任何命令。`shell` 用 `args` 启动 `program`，**不经过 shell**（所以没有引号处理，不能用 `&&`，也不能用管道：请写一个脚本再去调用它），并把消息放在 `OPENSTENTOR_MIDI_KIND`、`_CHANNEL`、`_NUMBER` 和 `_VALUE` 里；同时最多运行 8 个程序。连着多台调音台时，绑定作用于消息来自的那台调音台；在 `trigger` 旁边写上 `console`，可以是名称或密钥，就会把它发给另一台；写上 `source`，即某台调音台的完整密钥，它就只响应那台调音台。`shell` 程序会在 `OPENSTENTOR_CONSOLE` 里得到调音台的名称。`midi.note` 会向调音台发送音符，只有调音台被设置为响应 MIDI 输入时，才会有效果。会按下音效垫或发送音符的绑定在 0.4 秒内不会再次运行，这样调音台的回应就不会让它无休止地启动。

### 在这台电脑上做点什么

还有三个动作作用于电脑，而不是调音台。它们由“音效垫”页面（见下文）写入，也可以手写：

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

- `sound` 用播放资料库试听的程序播放一个文件（Linux 上是 `pw-play`，macOS 上是 `afplay`，Windows 上是 OpenStentor 自己）。`output` 是声音系统中一个节点的名称，如 `pw-dump` 所给；省略时用常用输出：仅限 Linux。`volume` 为 0 到 100（省略时为 100），仅限 Linux 和 macOS。`mode` 是 `toggle`（默认：按一下开始，再按一下停止）、`one_shot`（每按一下从头播放到结束）或 `hold`（按住音效垫时播放：音效垫还要发送它的松开，note 用 note off，控制器用与按下时不同的任何值，触发器没有 `value` 时则用 0；调音台断开时也会停止）。多个声音可以同时播放，最多十六个。播放器读不了的文件（例如 MP3）会用 `ffmpeg` 转换一次，副本保存在缓存文件夹里。
- `keys` 按下一个快捷键：修饰键 `Ctrl`、`Alt`、`Shift` 和 `Super`，再加一个键，比如 `F5`、`Space`、`Page Down` 或一个字母。桌面必须允许，见下文。
- `stop_sounds` 停止绑定启动的所有声音。同一个动作也在“设置”里“MIDI 绑定”编辑器的列表中，名为“停止这台电脑上的所有声音”。

声音从电脑发出，而不是从调音台发出。要把它送进直播，就给 `output` 填调音台某个通道的节点（“电脑”页面会列出它们）：声音随后通过承载该通道的推子进入混音。

在 Linux 上，按键通过 RemoteDesktop 门户（`org.freedesktop.portal.RemoteDesktop`）完成，GNOME 和 KDE 都提供它：OpenStentor 只请求键盘，使用 `persist_mode` 2（直到撤销），并把还原令牌保存在状态文件夹的 `keyboard-token` 里，这样桌面只会询问一次。然后它用 `NotifyKeyboardKeysym` 发送按键符号，先按修饰键，最后松开。在用户于音效垫编辑器里选择“允许按键”之前，不会按下任何键。如果权限被撤回，桌面可能会在按下时询问一次；如果被拒绝，或 20 秒内无人回答，令牌就会被忘记，音效垫会重新提供“允许按键”。一秒内无法按下的快捷键会被丢弃，以免落到别的窗口。令牌只有你能读取。在 Windows 和 macOS 上，以及没有该门户的桌面上，`keys` 什么也不做，“音效垫”页面会说明。

OpenStentor 没有运行时，这一切都不起作用：绑定由应用执行，应用必须在运行，窗口关闭后则在后台运行（“设置”，“后台”，“在后台保持运行”）。

### 从音效垫出发

在 MIDI 触发音效垫的编辑器里，“在这台电脑上”选择音效垫在这里做什么：什么也不做、播放声音、按下键盘快捷键、运行命令，或 OpenStentor 的动作。这个选择就是同一份列表里的一条绑定：编辑器会找到触发器与该音效垫的消息相符的绑定（音效垫的通道和音符或控制器编号；没有自己消息的音效垫，则是通道 1 上的控制器 0 到 63，编号与音效垫相同），并创建、修改或删除它。它会出现在“设置”的“MIDI 绑定”里，可以在那里重命名或删除，声音或快捷键在那里保持原样。绑定在 `source` 里带有调音台的密钥。在命令的参数里，带空格的参数要放在英文双引号之间。

选择某项绝不会打开“运行绑定”：它关闭时，音效垫会说明自己什么也不做，以及另外会有多少条绑定运行，并提供一个按键来打开它。不完整的选择会保留音效垫原来的动作，页面会说明那是什么。“无”会移除绑定，页面上可以撤销。按下或松开音效垫所运行的其他任何绑定也会列出：只属于这个音效垫的可以在那里移除；适用于任何通道、控制器的任何值，或在有多台调音台时适用于任何调音台的，只能在“设置”里更改。

两个音效垫发送相同的消息，或某个音效垫发送录音键的消息（通道 1 上的控制器 17，先 1 后 0）时，编辑器会说明，并提供没有其他东西发送的最小编号。使用它会写入该音效垫的 `padTriggerCustom` 和 `padTriggerControl`，写入方式与“自有消息”和“控制器”两行相同。音效垫的消息在编辑器里改变时，它的绑定会跟着改变，除非另一个音效垫发送旧消息或新消息，或新消息已经有绑定：那时它会留在旧消息上，页面会说明，并提供一个按键来移除它。

### 从音效垫切换 OBS 场景

一个音效垫可以切换 OBS Studio 的场景，或者开始和停止它的录制或直播。OpenStentor 连接 OBS 28 及以后版本的 WebSocket 服务器（工具，WebSocket 服务器设置；端口 4455）。在音效垫的编辑器里，“控制 OBS”提供“切换 OBS 场景”以及开始或停止录制和直播；对应的绑定是 `obs_scene`、`obs_recording` 和 `obs_streaming`。密码保存在“OBS”页“场景和音效垫”标签页对应的文件里，只有你能读取，也绝不会写进日志。问题只提示一次，而且这一切只有在 OpenStentor 运行时才起作用。

### 用 OBS 做一场节目

“OBS”页的“场景和音效垫”标签页把调音台变成一个小型视频切换台：“控制 OBS”保持一个连接，跟踪场景、演播室模式、录制、直播和音频输入。调音台的视频音效垫可以控制 OBS，一组音效垫也可以当场景切换器用（绑定 `obs_switch` 和 `obs_take`，转场为切换或淡入淡出）。Tally 把播出场景的音效垫点亮为红色，预览的为绿色。其他动作有 `obs_source`、`obs_mute`、`obs_replay`、`obs_screenshot`、`obs_virtual_cam`；虚拟推子可以让一个输入的音量在 -100 到 +26 dB 之间跟随它。每个请求的细节见[英文页面](https://github.com/BaptGosse/OpenStentor/blob/main/docs/automation.md)。

## 这台电脑的音效板

“音效垫”页面有两面：“在调音台上”和“在这台电脑上”。第二面是一块由音效键组成的板，音效键在这台电脑上播放声音库里的声音：想要多少个就有多少个，分成你自己起名的页。一个音效键有名称、颜色、声音、音量和一种工作方式：“切换”（按一下播放，再按一下停止）、“单次播放”（每按一下都从头播放）或“按住”（按住时播放）。正在播放的音效键会显示播放到哪里，再按一下就停止；Esc、“停止所有声音”键以及同名的全局键盘快捷键都能停止一切。添加文件的方式是把文件拖到板上、从声音库里添加，或者从一个声音音效垫添加（当声音在声音库里有同名文件时，用它菜单里的“添加到音效板”）。音效键用拖动来移动，也可以用 Ctrl 加方向键。文件已经不在的声音会标为“缺失”，可以给它换一个。

输出只需为整块板选一次：系统的常用输出，或调音台的一个通道，后者会通过该通道的推子把声音送进直播流。不会向调音台写入任何内容。这块板保存在数据文件夹的 `soundboard.json` 里，先写入临时文件，再改名。它带有 `version`；只有文件不存在才算空板，读不出来的文件会原样保留，版本比本程序所写版本更高的文件会在能读出的范围内显示，并且绝不会被覆盖，这样较新版本保存的内容就不会丢失。

一个音效键可以由下面这些方式播放：

- 在页面上点击或触摸；
- 调音台的一个音效垫：在音效键的编辑器里，“由调音台上的音效垫播放”列出 MIDI 触发音效垫，所做的选择就是“设置”，“MIDI 绑定”里回应该音效垫消息的那条绑定（见“从音效垫出发”），当音效键的声音、音量、模式或输出变化时，音效键会让它保持最新。只有当这条绑定恰好还是音效键放进去的那个声音时，音效键才会动它：如果这期间音效垫改做了别的事，或者绑定已在“设置”里被删除，音效键就会放开这个音效垫，并说明这个音效垫现在做什么。选择一个“已有设置”的音效垫，会替换它的动作，说出被替换掉的动作，并提供“撤销”。音效键会记住它的音效垫所在的调音台，所以第二台调音台绝不会被写入同一个编号；一个音效垫只属于一个音效键；“按住”音效键如果放在不发送松开的音效垫上，会提示这一点：声音会一直播放到结束；
- 全局键盘快捷键，在高级模式下：音效键随后会出现在“设置”，“键盘快捷键”里，名为“在音效板上播放 NAME”，并附有做同样事情的命令。请重新选择按键，让桌面来询问授权；
- 命令行和本地 API：`openstentor sound play NAME`，以及带 `name` 的 `sound.play`。名称未知时返回 `unknown_sound`，两个音效键共用的名称返回 `invalid_params`，声音已不在时返回 `failed`，而应用没有运行时，`sound play` 返回 `not_running`，和其他需要应用运行的命令一样。按住时才播放的音效键，用这种方式请求时会一直播放到结束。通过网络（WebSocket、OSC）时，错误绝不带文件的路径：已不在的声音只用它音效键的名称来指明。

一个声音如果在文件还在转换时就被停止（按 Esc、松开、`sound.stop`、移除音效键），转换结束后不会启动。最多同时播放 16 个声音。声音绝不会在应用打开时或导入之后自己启动：只有按键、音效垫、快捷键或命令才会启动。在演示模式下什么也听不到。

## 桌面：通知、键盘快捷键和通知区域

这三项都在应用里，不是单独的程序，它们只通过上面的命令起作用，并且受同样的保护：命令行写不进调音台的东西，它们也写不进去。

### 通知

“设置”里的“通知”为每一种通知提供一个开关。除了最后一种，其余都默认开启。

| 通知 | 何时 | 按钮 |
|---|---|---|
| 录音时调音台断开 | 正在录音的调音台不再响应 | |
| 录音空间快满了 | 剩余的录音时间不足 15 分钟，每次录音只提醒一次 | |
| 录音结束 | 一次录音结束：会说出它的时长 | 复制：在最新的录音上打开“录音”页面，不会开始复制 |
| 长时间复制或导出完成 | 操作用了超过 20 秒，并且窗口不在最前面 | |
| 调音台已恢复 | 调音台消失之后重新响应 | |

规则：录音进行时，只有前两种会提醒。你刚刚在窗口里做的事不会被提醒（窗口在最前面时结束的录音或完成的复制保持安静），一个事件只给出一条通知。调音台只是在短暂卡顿之后被重新读取，不算“断开”。

Linux 和各种 BSD 使用桌面的服务 `org.freedesktop.Notifications`，GNOME、KDE 和其他桌面都能响应它，Flatpak 也可以调用它（它的清单允许这样做）。Windows 显示一个由 PowerShell 生成的 toast，名称是 OpenStentor，macOS 使用 `osascript`；目前这两者都不显示按钮。系统拒绝时，消息会留在窗口里。

### 全局键盘快捷键

“设置”里的“键盘快捷键”列出每个快捷键的作用：

| 操作 | 命令行 |
|---|---|
| 开始或停止录音 | `openstentor record toggle` |
| 添加标记 | `openstentor record marker` |
| 全部静音（紧急）；再按一次，取消由它静音的通道的静音 | `openstentor mute-all toggle` |
| 静音或取消静音通道 1 到 9 | `openstentor channel N mute toggle` |
| 按下当前组的音效垫 1 到 8 | `openstentor pad shown N` |
| 监听通道 1 到 6 | `openstentor channel N listen toggle` |

“全部静音”会为每台调音台记住由它静音的通道。只要其中还有通道处于静音，再按一次就只取消这些通道的静音，不动其他通道：你自己静音的通道保持静音，你之后打开的通道也不会再次静音。如果所有通道都是你自己静音的，按下不会有任何作用。命令没有这种记忆：所有通道都静音时，`mute-all toggle` 会取消全部静音。

一开始没有设置任何按键，OpenStentor 也永远不会替你选。桌面提供 GlobalShortcuts 门户的地方（GNOME 48 及更高版本、KDE，在 Wayland 上，在 X11 上通常也有），“选择按键”按钮会注册这些快捷键，桌面会显示它自己的对话框，你在里面为每一项选择按键。桌面会保存它们，选定之后，每次启动都会重新注册。按一次键就是一次操作，即使窗口有焦点、也听到了这次按键：同一个操作在 0.4 秒内被听到两次，只会执行一次；按住一个键不放，也只会执行一次。门户重新启动后，快捷键会重新注册；如果桌面结束了它们，窗口和设置会说明。

在 Windows、macOS 和没有门户的桌面上，OpenStentor 目前还不会自己设置任何快捷键。页面会这样说明，并给出每个操作的确切命令和一个“复制”按钮：请在你系统的键盘设置里绑定它。使用 Flatpak 时，命令是 `flatpak run --command=openstentor io.github.baptgosse.OpenStentor ...`。

### 通知区域的图标

应用留在后台时（“设置”里的“后台”），它的图标在录音时是红色圆点，所有通道都静音时是橙色，有调音台断开时是灰色；它的提示文字会用你的语言说明。它的菜单包含状态、开始录音或停止录音、全部静音或恢复通道、添加标记、显示 OpenStentor 和退出。

没有扩展“AppIndicator and KStatusNotifierItem Support”，GNOME 不会绘制这样的图标。找不到时，“设置”会这样说明，并且关闭窗口会退出应用，而不是把它藏进一个永远不会出现的通知区域。

为了截图，演示模式下 `OPENSTENTOR_DESKTOP_STATE` 接受这些词：`shortcuts-bound`（示例按键）、`shortcuts-none`（没有门户）、`shortcuts-failed`、`notifications-none`；“设置”的状态 `tray-gnome` 和 `tray-ok` 通过 `--state` 使用。演示从不向桌面发送通知，也从不向它注册快捷键。

## 偏好设置

| 键 | 默认值 | 含义 |
|---|---|---|
| `api_socket` | `true` | 本地套接字（同时也是单实例） |
| `bridge_listen` | `"127.0.0.1"` | WebSocket 和 OSC 桥接的地址 |
| `websocket_enabled`、`websocket_port` | `false`、`9171` | WebSocket 桥接 |
| `websocket_origins` | `[]` | 除 localhost 之外允许的网页来源 |
| `osc_enabled`、`osc_port`、`osc_feedback` | `false`、`9172`、`""` | OSC 桥接 |
| `midi_enabled`、`midi_bindings` | `false`、`[]` | MIDI 绑定 |
| `keep_in_background`、`start_hidden` | `false`、`false` | 关闭窗口后应用继续运行（Linux 上在通知区域显示图标）；启动时不显示窗口 |
| `notify_lost`、`notify_full`、`notify_ended`、`notify_copied`、`notify_back` | 前四个为 `true`，其余为 `false` | 五种通知 |
| `shortcuts_chosen` | `false` | 全局快捷键已经选过一次：每次启动都会向门户请求它们 |
| `physical_level`、`restore`、`board_import`、`unused_files` | `false` | 仍在测试中的行为，见下文 |

应用的“设置”页面可以编辑以上所有设置，修改立即生效（不用重启），可以按需显示令牌、复制令牌或者更换令牌，还有一个 MIDI 绑定的编辑器，里面的“学习”按钮会从按下的音效垫读出触发器。`physical_level`（默认 `false`）会打开一个仍在测试中的行为，用来设置物理通道的电平；它曾在真实的调音台上导致声音被切断，所以除非你在帮忙测试，否则请保持关闭。`restore` 允许把保存的 Show 写回去，`board_import` 允许用一个面板文件替换音效垫，`unused_files` 允许从调音台上删除声音。这三项只在模拟的调音台上试过：打开其中任何一项之前，请先在调音台上保存好你的 Show。

桥接如果无法启动（端口被占用、地址有误），会在终端里报告，应用则继续运行。

## 安全

- 套接字创建在你的运行时文件夹里，权限为 0600，并且会检查每个连接进程的用户 ID，所以只有你自己的程序才能使用它。因此，任何以你的身份运行的程序都能控制调音台：这正是这个接口的用途。
- 崩溃留下的陈旧套接字会被替换；仍有回应的套接字绝不会被替换。
- 网络桥接**默认关闭**，并且只绑定到 localhost。如果把 `bridge_listen` 设成别的地址，WebSocket 仍然需要令牌，而 OSC 完全没有身份验证：任何能访问这个 UDP 端口的人，都能按你的音效垫。请只在可信的网络里使用 OSC。
- shell 命令只会来自你自己偏好设置文件里的绑定。任何接口的任何方法，不论本地还是网络，都不能创建、修改或运行它。
- 开发者访问（`raw.*`）需要本地套接字和明确的 `unsafe: true`（`--unsafe`）。凭据（Wi-Fi、账号）绝不会出现在正常的回答里；保存的 Show 会略去它们，除非你要求 `include_credentials`。
- 请求有大小限制，慢客户端会被断开；没有速率限制，所以不要把令牌交给你不信任的程序。
- OBS 停靠窗口默认关闭，并且只监听 `127.0.0.1`。它的地址带有自己的密钥，和 API 令牌、已配对的手机都无关：页面和它的 WebSocket 会拒绝缺失或错误的密钥（401）、不是 `127.0.0.1:<端口>` 或 `localhost:<端口>` 的 `Host`、以及不是它自己的 `Origin`（403），并且只能用到上面 OBS 一节列出的方法和主题。拿到这个地址的人可以在这台电脑上按你的音效垫和停靠窗口的按键，所以不要分享；“新地址”会替换它并断开已打开的停靠窗口。
