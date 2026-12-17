# 与官方 RØDECaster 工具的功能对照

本页列出 RØDECaster Pro II（以及它较小的兄弟 RØDECaster Duo）通过自己的触摸屏和 RØDE 的桌面软件能做什么，以及 OpenStentor 目前覆盖了其中多少。内容依据 RØDE 公开的用户指南、帮助文章和固件发布说明写成（来源和数值细节见 [reference-values.md](reference-values.md)）。它没有照搬 RØDE 的文字。

各列的含义：

- **官方在哪里提供**：`console`（只能在触摸屏和按键上操作）、`app`（只能在官方桌面应用里操作）、`both`。
- **起始固件**：首个提供该功能的固件，仅限 RØDE 有文档记载的情况；`1.0.0` 表示“从发布起就有”；短横线表示资料里没有说明。
- **OpenStentor 现状**：`yes`、`yes (sim)`、`partial`、`no`、`out of scope` 或 `n/a`，依据代码和测试手册判断。
  `yes` 表示在真实控制台上看到过它正常工作。`yes (sim)` 表示已经写好，
  并且可以配合内置的模拟控制台使用，但还没有在真实控制台上确认。测试已经写好，但还没有运行过，
  所以 `(sim)` 并不表示已测试。`partial` 会在备注里说明缺什么。请把这一列当作一张快照：代码变化很快。
- 本来就只有官方工具能做的事，标为**范围之外**（out of scope），并指向官方工具。

名称说明：RØDE 现在把它的桌面应用称为“RØDECaster App”（随应用 2.0.94 于 2025 年 5 月推出）。较早的指南和一些页面仍然写作“RØDE Central”，如今它是 RØDE 另一款多产品应用的名称。

## 1. 输入和麦克风

| 功能 | 官方在哪里提供 | 起始固件 | OpenStentor 现状 | 备注 |
|---|---|---|---|---|
| 四个 XLR/TRS 组合输入（麦克风、线路、乐器） | both | 1.0.0 | yes (sim) | 输入列表和每个输入的状态都能读取；能写入哪些，见下面各行。 |
| 以 dB 为单位的麦克风增益（加减步进） | both | 1.0.0 | yes (sim) | 前置放大的范围是 0 到 76 dB。 |
| 幻象电源（48 V）开关 | both | 1.0.0 | yes (sim) | |
| 麦克风类型（“mic locker”：每支麦克风各自的电平和音色） | both | 1.0.0 | yes (sim) | 可以选择控制台提供的十一种类型。 |
| 通用动圈 / 电容、线路输入、乐器输入模式 | both | 1.0.0 | yes (sim) | 自 1.2.0 起，增益和处理状态按输入类型分别记住。 |
| 相位（极性）翻转 | console | - | yes (sim) | 公开指南中没有记载。 |
| 相邻输入的立体声链接（1-2、2-3、3-4） | both | 1.0.0 | yes (sim) | 链接后的一对被硬声像分别摆在左和右，每个推子有两个电平表。 |
| 通道颜色 | both | 1.0.0 | yes (sim) | |
| 自定义通道名称 | console | - | partial | 你可以在“通道”页面点标题给通道起名；名字保存在这台电脑上，每台调音台、每个通道各有一个，从不写入调音台。通道播放你起名时的那个来源时，名字才会显示；清空后恢复来源的名称。 |
| 蓝牙通道（一次一台设备） | both | 1.0.0 | yes (sim) | 增益和微调自 1.1.2 起生效。 |
| USB 1 Main、USB 1 Chat、USB 2 通道 | both | 1.0.0 | yes (sim) | 可以选择来源并设置它的电平。 |
| 无线通道：内置 RØDE Series IV 接收器（Pro II 上两个，Duo 上一个） | both | 1.2.0 | partial | 无线通道可以分配给推子。“设置”里的“无线麦克风”和“通道”页面会显示每个接收器的发射器：是否连接、电池、静音和录音，以调音台发来的为准。还没有从真实发射器读到过任何内容，所以这些值的含义只是按名称做出的最佳解读（见 [values.md](protocol/values.md) 的 2.4 节）。发射器的名称不会发送，只有它的型号，而这是一种可能的解读。 |
| 配对新的无线发射器或取消配对，状态（连接、录音、静音、电量） | both | 1.2.0 | partial | 状态只读取，从不写入。配对和取消配对在调音台上完成。序列号默认隐藏，直到你要求显示，也从不进入日志或导出文件。信号数值在高级模式下按发来的原样显示：它们的刻度未知。 |
| 在调音台上控制无线 PRO 发射器 | console | 1.3.2 | no | |
| 接在 USB 2 上的 Wireless GO II / GO（第 3 代）/ ME / PRO 接收器，作为额外的立体声通道 | both | 1.5.0 | no | |
| 接在 USB 2 上的 Wireless MICRO CAMERA 接收器 | both | 1.6.5 | no | |
| 由 USB 2 承载的 RØDE USB 麦克风（PodMic USB、NT-USB+、NT-USB Mini、VideoMic NTG、VideoMic GO II、XCM-50、XDM-100） | both | 1.3.2 | no | 调音台自己的处理对它们不起作用；麦克风自带的处理在通道画面里控制。RØDE 不支持第三方 USB 麦克风。 |
| 作为调音台输入的 CallMe 通道（远程嘉宾） | both | 1.6.3 | partial | 可以把通话通道分配给一个推子并设置它们的电平。见第 9 节。 |
| 虚拟设备输入（Game、Music、A、B） | both | 1.3.4 / 1.4.4 | yes (sim) | 在 Linux 上，Computer 页面会把应用程序移到它们上面。 |
| 3.5 mm TRRS 耳麦输入（仅 Duo） | console | Duo launch | yes (sim) | 与 Headphones 1 的混音共用。 |

## 2. 通道处理

| 功能 | 官方在哪里提供 | 起始固件 | OpenStentor 现状 | 备注 |
|---|---|---|---|---|
| 每个通道的处理开关（SMART 音效垫除外的任何通道） | both | 1.0.0 | yes (sim) | 1.3.3 中已修复：关闭处理后重启，处理仍然是开着的。 |
| 简易编辑器（Depth、Sparkle、Punch） | both | 1.0.0 | yes (sim) | 显示的刻度是推测的，有待在硬件上确认。 |
| 高级编辑器，每个 APHEX 处理器一页，带实时可视化 | both | 1.0.0 | yes (sim) | 曲线绘制了均衡器、滤波器、噪声门、消齿音器和压缩器。增益衰减不显示：调音台没有为它发送任何数值（见“广播”测量那一行）。 |
| 高通滤波器 | both | 1.0.0 | yes (sim) | 一些范围扩展标志的含义不明。 |
| 噪声门（阈值、启动、保持、释放、范围、滞后） | both | 1.0.0 | yes (sim) | 显示单位仍在校准中。标签已在 1.0.6 中修正。 |
| 去齿音器 | both | 1.0.0 | yes (sim) | |
| 压缩器 | both | 1.0.0 | yes (sim) | 压缩比的处理已在 1.6.3 和 1.7.0 中修复。压缩比的显示曲线尚未确认。 |
| 三段参量均衡器（低频搁架、中频钟形、高频钟形、增益、Q 值） | both | 1.0.0 | yes (sim) | |
| Aural Exciter | both | 1.0.0 | yes (sim) | 噪声问题已在 1.5.2 中修复。 |
| Big Bottom | both | 1.0.0 | yes (sim) | |
| 声像 | both | 1.0.0 | yes (sim) | 立体声链接的通道是硬声像。 |
| 处理预设：Neutral、Podcast Studio、Broadcast | both | 1.0.0 | yes (sim) | 预设的选择可以写入；1.0.8 之前，新建 Show 时不会清除预设。 |
| 保存和删除用户的处理预设 | console | 1.0.0 | partial | 你的预设保存在电脑上，不在控制台上。 |
| 始终开启的通道效果：混响和回声 | console | 1.0.0 | yes (sim) | 混响和回声在 Channels 页面的 Effects 步骤里。 |
| 在 Broadcast 电平显示模式下显示的增益衰减表 | console | 1.0.0 | no | 没有可画的东西：调音台的状态里只有电平和峰值表，协议的任何文档也没有给出压缩器、噪声门或消齿音器所削减量的数值。宁可不显示，也不凭空编造。测试手册（E05-40）会向调音台去要它。 |
| 语音效果的精细控制 | console | 1.0.9 | yes (sim) | Channels 页面的 Effects 步骤里有它们。 |

## 3. 推子和混音

| 功能 | 官方在哪里提供 | 起始固件 | OpenStentor 现状 | 备注 |
|---|---|---|---|---|
| 六个物理推子和三个虚拟推子（Pro II）；四个加三个（Duo） | both | 1.0.0 | yes | 显示实时位置、颜色和静音状态。 |
| 把任意输入分配给任意推子；拖放式布局 | both | 1.0.0 | partial | 音源分配可以写入；布局编辑界面还不完整。 |
| 在电脑上控制推子电平 | app | - | yes | 已在虚拟推子上确认。只有在设置里打开之后，才能写入实体推子的电平。 |
| 每个通道的静音 | both | 1.0.0 | yes | 可在 Console 页面、Mixes 页面和命令行中进行。 |
| 每个通道的监听（独奏），推子后或推子前模式 | both | 1.0.0 | yes | 独奏只能在 Headphones 1 上听到。 |
| 同时按下监听和静音，开启回送通道 | console | 1.0.0 | no | |
| 电平表：Default 或 Broadcast（dBFS 加增益衰减） | console | 1.0.0 | partial | 样式可以在“设置”里选择；增益衰减不显示，调音台没有为它发送任何数值。 |
| 单位增益标记，“推子在零位”的提示 | console | 1.0.5 | yes (sim) | 在“混音”“电脑”和“调音台”页面绘制的推子上：长刻度在 0 dB，对面有第二个刻度；推子帽停在 0 dB 时两者都会变粗，推子推到最低时最下面的刻度变成又长又红。不会写入任何内容。 |
| 旋钮：按下在监听输出和虚拟通道之间切换，按住则让选中的虚拟通道静音 | console | 1.0.5 / 1.0.6 | no | 只能在硬件上操作。 |
| 每个输出的自定义子混音：每通道电平，带偏移量地与主混音关联，静音 | both | 1.0.8 | yes (sim) | 电平、与主混音的关联和静音在 Mixes 页面的矩阵里设置。 |
| 每个输出的 Mix-Minus（USB Chat、USB 2 和 CallMe 默认开启） | both | 1.0.0 | yes (sim) | 每个输出都可以不包含它自己的来源。 |
| 每个输出的 Main Mix 选项（自 1.1.2 起，耳机默认开启） | both | 1.1.2 | yes (sim) | |
| USB 1 Main、USB 1 Chat、USB 2 和蓝牙的自定义路由 | both | 1.0.5 | yes (sim) | |
| 闪避（Ducking，带深度控制，也作用于音效通道） | console | 1.3.2 / 1.3.3 | yes (sim) | 可以在 Mixes 页面设置闪避深度。 |
| 紧急静音 | console | - | partial | 只读。 |

## 4. 输出和监听

| 功能 | 官方在哪里提供 | 起始固件 | OpenStentor 现状 | 备注 |
|---|---|---|---|---|
| 四个耳机输出（Pro II），两个（Duo），各自带独立的硬件电平旋钮 | console | 1.0.0 | partial | 电平可以读取。 |
| 耳机类型：高灵敏度或低灵敏度 | both | 1.0.0 | yes (sim) | 用来优化增益结构。 |
| 耳机混音模式（默认 Main Mix；自定义） | both | 1.1.2 | yes (sim) | |
| 立体声平衡监听（音箱）输出，用旋钮调节电平 | console | 1.0.0 | partial | 电平跟随控制台的旋钮；可以设置静音、自动静音和固定电平。 |
| 麦克风推子推起时，监听自动静音 | both | 1.0.0 | yes (sim) | 自 1.0.4 起，只有麦克风推子才会触发自动静音。 |
| 蓝牙输出自动静音 | both | 1.0.4 | yes (sim) | |
| 固定（线路电平）的监听输出电平 | both | 1.0.0 | yes (sim) | |
| 在录音回放画面里控制监听和蓝牙的输出电平 | console | 1.0.5 | no | |
| 主控 Compellor（作用于 Main Mix 输出的压缩器） | both | 1.0.0 | yes (sim) | 自 1.3.2 起应用于主混音的录音文件。 |
| 输出延迟，0 到 2 秒，步进 1 毫秒（100 毫秒按钮） | both | 1.0.0 | partial | 主混音的延迟可以按毫秒调，也可以按 100 ms 的按键调，范围 0 到 2 秒。调音台只保存一个延迟（`masterDelayOn`、`masterDelaySeconds`），其他输出的属性都不知道，所以没有可提供的逐输出延迟。 |
| USB 1 Main 立体声或多轨切换 | both | 1.0.5 | yes (sim) | 更改时控制台会短暂断开连接；OpenStentor 会先询问。 |
| 扩展（虚拟设备）USB 1 输入模式 | both | 1.3.4 | no | Windows 和 macOS 驱动的功能。 |
| 监听模式（推子前/推子后） | both | 1.0.0 | yes (sim) | |

## 5. SMART 音效垫（所有类型）

| 功能 | 官方在哪里提供 | 起始固件 | OpenStentor 现状 | 备注 |
|---|---|---|---|---|
| 每组 8 个音效垫，共 8 组（64 个动作），Pro II；6 个音效垫，48 个动作，Duo | both | 1.0.0 | yes | 切换音效垫组和音效垫列表。 |
| 音效垫的名称、颜色 | both | 1.0.0 | yes (sim) | |
| 清除音效垫，更改音效垫类型 | both | 1.0.0 | yes (sim) | |
| 切换音效垫组时，音效垫的选项会被清除（行为） | console | 1.0.5 | n/a | |
| 声音音效垫：指定一个 WAV 或 MP3 文件 | both | 1.0.0 | yes | 通过传输模式；用 ffmpeg 转换为 48 kHz、24 位的立体声 WAV。 |
| 声音音效垫：把音频导出到电脑 | app | 1.0.0 | yes (sim) | 整段保存，或按边界裁剪后保存。 |
| 声音音效垫的播放方式：Toggle / One Shot / Hold | both | 1.0.0 | yes (sim) | |
| 声音音效垫：Loop（循环，One Shot 下没有） | both | 1.0.0 | yes (sim) | |
| 声音音效垫：Replay 或 Continue（在 Toggle 下） | both | 1.0.2 | yes (sim) | |
| 声音音效垫：裁剪起点和终点、淡入淡出、拖动条 | both | 1.0.0 | yes (sim) | 有单独的页面。 |
| 声音音效垫：每个音效垫的微调（增益） | both | 1.3.2 | yes (sim) | 自 1.4.4 起，微调会在重启后保留。 |
| 声音音效垫：直接从调音台录进一个音效垫 | console | 1.0.0 | yes | 电脑从主混音、某一个通道或电脑自己的声音录制，然后把它放到音效垫上。先支持 Linux。 |
| 声音音效垫：回送通道路由，包括 CallMe | both | 1.6.4 | no | |
| 效果音效垫：选择一个麦克风通道（自 1.1.1 起，每个音效垫一个） | both | 1.1.1 | yes (sim) | 可以选择四支麦克风和两个无线通道。 |
| 效果音效垫：锁定（Latching）或瞬时 | both | 1.0.0 | yes (sim) | |
| 效果音效垫：混响（低切、高切、大小/类型） | both | 1.0.0 | partial | 可以设置数量、低切和高切。大小从调音台的五种里选，因为名称未知，所以叫 1 到 5；它放在“测试中”后面。 |
| 效果音效垫：回声（电平、低切、高切、最长 1 秒的延迟、衰减） | both | 1.0.0 | yes (sim) | |
| 效果音效垫：扩音喇叭（强度） | both | 1.0.0 | yes (sim) | |
| 效果音效垫：机器人（三种声音类型、电平）、变声、变调（粗调和细调，上下各 12 个半音） | both | 1.0.0 (more control 1.0.9) | partial | 可以设置机器人、变声和变调。三种机器人类型在“测试中”后面选择，因为名称未知，所以叫 1 到 3。机器人的电平会显示，音效垫编辑器从不改它，因为它的含义只是猜测；复制、移动或交换音效垫、新的效果音效垫、音效板导入和还原都会带着它的值，音效板导入会拒绝超出该属性范围的值。 |
| 混音音效垫：Censor（默认的哔声或自定义录制的声音，锁定或瞬时，自 1.6.9 起可微调电平） | both | 1.0.0 | partial | 可以设置哔声的电平和模式；自己的声音在控制台上选择。 |
| 混音音效垫：Trash Talk（切断送往 Mix-Minus 的 USB 和蓝牙通道的信号） | both | 1.0.0 | yes (sim) | |
| 混音音效垫：Fade In/Out（淡入淡出时间，Exclude Host 选项） | both | 1.0.0 | yes (sim) | |
| 混音音效垫：Back Channel（选择参与的音源） | both | 1.0.0 | yes (sim) | 可以勾选按住音效垫时能听到你的来源。 |
| 混音音效垫：Ducking | both | 1.0.0 | yes (sim) | |
| 触发音效垫：MIDI 消息（CC 或 Note、编号、通道、值，开 / 关 / 两者） | both | 1.0.0 | yes (sim) | 自 1.0.8 起，MIDI 映射从通道 1 开始。 |
| 触发音效垫：在电脑上播放声音 | none | - | partial | 触发音效垫的编辑器里有“在这台电脑上”：资料库里的一个声音、输出（常用输出或调音台的一个通道，Linux）、音量（Linux 和 macOS）、toggle、one shot 或 hold，以及全部停止。不是官方功能。还没有在真实调音台上听到过。 |
| 触发音效垫：键盘快捷键 | none | - | partial | 快捷键通过按下它来录入。它经由桌面的 RemoteDesktop 门户（GNOME、KDE）按下，门户只会询问一次；Windows、macOS 和没有该门户的桌面按不了，页面会说明。不是官方功能。 |
| 触发音效垫：运行命令或 OpenStentor 的动作 | none | - | yes (sim) | 在音效垫上设置；绑定就是“设置”里“MIDI 绑定”的那一条。只有 OpenStentor 运行时才起作用。 |
| Quick Dial 音效垫（CallMe，自 1.7.0 起带有通话状态指示） | both | 1.6.5 | partial | 可以设置电话簿条目和通话位。 |
| 同步（Sync）模式下的视频音效垫（Input 1-4、Scene A-E、Media A-E、Overlay A-E、Auto、Cut、FTB） | console | 1.7.3 | yes (sim) | 可以选择动作及其输入或字母。 |
| 在屏幕上显示音效垫的播放进度 | console | - | yes (sim) | 音效垫的声音播放时，音效垫底部会有一条进度条，在“音效垫”页面和“调音台”页面都有，数据来自 `padProgress`。不会写入任何内容。不知道真实调音台在播放声音时是否会推送这个值：测试手册（E07-116）会去查。 |
| 复制、移动、导入和导出整组音效垫 | none | - | yes (sim) | 导入默认关闭，需要先在 Settings 里打开。 |

## 6. 录音和存储

| 功能 | 官方在哪里提供 | 起始固件 | OpenStentor 现状 | 备注 |
|---|---|---|---|---|
| 同时录到 microSD（SDHC/SDXC）和 USB-C 驱动器 | console | 1.0.0 | partial | 存储卷、剩余空间和录音位置都能读取。 |
| 格式化 / 清空存储卡或驱动器 | console, app | 1.0.0 | no | 有意没有做，直到弄清楚每一次写入为止。 |
| 用 REC 键开始、停止、暂停；两种按键模式（短按暂停，或短按停止） | console | 1.0.0 | yes (sim) | 可在 Console 和 Recordings 页面开始、暂停、继续和停止。 |
| 最短录音时长 3 秒 | console | - | n/a | |
| 录音时放置标记（点按计时器；自 1.0.2 起暂停时也会放一个，自 1.6.3 起，暂停期间录的内容里也有） | console | 1.0.2 | yes (sim) | 录音时可以添加标记。 |
| microSD / USB 上的多轨：关闭、推子前或推子后 | both | 1.0.0 | yes (sim) | |
| 多轨文件中绕过处理 | console | 1.0.0 | yes (sim) | 主混音文件仍然经过处理。 |
| 多轨内容跟随调音台的通道排列（包括 CallMe 和无线） | console | 1.7.3 | no | CallMe 通道不在 USB 多轨里。 |
| 录音列表和在调音台上回放，15 秒和 30 秒的跳转，标记之间的跳转 | console | 1.0.0 | partial | 在调音台上：列表、播放和停止。在副本上：从任意位置播放、15 秒和 30 秒的跳转、1x 到 2x、标记。 |
| 在调音台上的非破坏性裁剪和淡入淡出 | console | 1.0.0 | partial | 在电脑上的副本里进行，副本永远不会被修改：剪切会应用到导出的文件上。 |
| 删除录音（在调音台上或者在应用里） | both | 1.0.0 | partial | 电脑上的副本会移到回收站；在调音台上删除要在调音台上进行。 |
| 从 SD 卡下载录音 | app | 1.0.0 | yes (sim) | 每个文件复制后都会检查。 |
| 用平台预设或自定义格式、采样率、比特率、响度导出；裁剪；批量导出 | app | - | partial | WAV、FLAC、MP3、AAC 或 Opus，按播客或视频网站要求的音量，带剪切、封面和章节；高级模式下采样率可选 44.1 或 48 kHz（默认与录制时一致；Opus 始终是 48 kHz，MP3 不会超过 48 kHz）。 |
| 到 DAW 的 USB 多轨：16 个通道 | both | 1.0.0 | no | Linux：由 PipeWire 提供这个设备。 |
| REC 键发送 MIDI CC 17（通道 1），用来启动 DAW | console | 1.0.0 | no | |
| 把录音上传到 RØDECaster Studio | both | 1.8.0 beta | out of scope | RØDE 的云服务；不在范围内。 |

## 7. Show（配置快照）

| 功能 | 官方在哪里提供 | 起始固件 | OpenStentor 现状 | 备注 |
|---|---|---|---|---|
| 把完整配置作为 Show 导出到 microSD 或 USB 驱动器 | console | 1.0.0 | yes | OpenStentor 改为保存到电脑，并去掉其中的凭据。 |
| 导入一个 Show | console | 1.0.0 | partial | OpenStentor 会恢复它自己保存的 Show；恢复默认关闭，需要先打开。 |
| 用设置向导新建 Show；保留静音和独奏（1.0.2） | console | 1.0.0 | no | |
| 设置向导（语言、时间、固件、耳机、调音台布局） | console | 1.0.0 | no | |
| 与旧固件导出的 Show 兼容 | console | 1.0.7, 1.6.4 | n/a | 恢复旧的 Show 时必须处理。 |
| 比较、重命名、复制 Show | none | - | yes (sim) | 对保存在这台电脑上的 Show 进行。 |

## 8. 音效板和文件传输

| 功能 | 官方在哪里提供 | 起始固件 | OpenStentor 现状 | 备注 |
|---|---|---|---|---|
| 传输模式（调音台开放存储；音频暂停） | app | 1.0.1 | yes | 用完之后总会退出传输模式。 |
| 把声音文件拖放到音效垫上 | app | 1.0.0 | yes (sim) | 文件对话框（zenity 或 kdialog）或路径输入框。 |
| 只接受 WAV 和 MP3；损坏的文件会被删除 | both | 1.0.1 | yes (sim) | OpenStentor 会转换成调音台原生的 WAV 格式。 |
| 4 GB 的内部存储，用于音效垫的声音 | both | 1.0.0 | partial | 发送前会检查空间；可以列出并删除未使用的文件。 |
| 在电脑上由音效垫触发的音效板 | none | - | no | 已在计划中。 |

## 9. 蓝牙、网络和通话

| 功能 | 官方在哪里提供 | 起始固件 | OpenStentor 现状 | 备注 |
|---|---|---|---|---|
| 蓝牙配对（Settings、System、Bluetooth），宽带语音；一次一台设备 | console | 1.0.0 | partial | 读取状态：是否连接、配对了几台设备、是否可见，以及什么都没连接时该怎么做。手机的地址从不显示，配对在调音台上完成。 |
| 蓝牙耳机输出设备的支持、自动静音、环境噪声处理 | console | 1.0.2 / 1.0.4 / 1.0.6 | no | |
| Wi-Fi（2.4 和 5 GHz）和以太网，可同时连接 | console | 1.6.3 | partial | “设置”里的“网络和 Bluetooth”会说明连接了什么（Ethernet、Wi-Fi），什么都没连接时该怎么做，并会指出 Wi-Fi 密码被拒绝。名称和地址默认隐藏，直到你要求显示；密码从不读取、显示或写入日志。信号强度调音台不发送。自 1.0.4 起支持 WEP；WPA3 网络不列出（1.6.6）。 |
| 日期和时间、NTP 同步、时区、在主屏幕上显示 | console | 1.0.7 | partial | 时区、夏令时、时间格式和主屏幕上的时钟会显示。日期、时间和 NTP 设置不在调音台的状态里，所以应用会说明这一点，而不是显示一个数值。时间格式和主屏幕时钟只在“设置”里“测试中”后面才会写入。时区只读取，从不写入：只有一个时区有名称，写入也不会改变时钟。 |
| 语言（10 种界面语言） | both | 1.0.0 | yes (sim) | 设置控制台屏幕的语言。 |
| RØDE CallMe：RØDECaster 之间凭代码互相通话 | console | 1.6.3 (final 1.6.5) | no | 需要在 RØDE 的门户网站上注册设备。 |
| CallMe 网页浏览器嘉宾（网址和二维码） | console | 1.6.3 | no | |
| CallMe 主持开关、接听或拒接、最多两位来电者排队 | console | 1.6.3 | partial | 托管开关和每个通话位的状态（空闲、连接中、通话中、即将结束）用平实的文字显示，从不更改。通话的另一端从不读取。 |
| CallMe 的 Quick Dial 位置，删除确认（1.6.8） | console | 1.6.3 | no | |
| CallMe Pro：SIP（UDP、TCP、TLS、自动接听）、编解码器（Opus、G.722、G.711、PCM）、抖动缓冲、最多三个通道 | console | 1.6.3 | partial | 会显示是否填写了账户、调音台是否已注册；账户名默认隐藏，直到你要求显示，密码从不读取。不更改。付款不在范围内。 |
| CallMe：Icecast 流媒体输出（“CALLME ICECAST”） | console | 1.7.4 beta | no | |
| CallMe 音频的端到端加密 | console | 1.6.3 | n/a | |
| Tailscale 或其他专用网络的使用 | none | - | n/a | 不是官方功能。 |

## 10. MIDI

| 功能 | 官方在哪里提供 | 起始固件 | OpenStentor 现状 | 备注 |
|---|---|---|---|---|
| USB MIDI 设备（USB 1 上的“RØDECaster Pro MIDI”），在系统设置里启用 | both | 1.0.0 | yes (sim) | |
| 默认的音效垫消息：通道 1 上的 CC，按位置编号 | console | 1.0.0 | partial | 触发音效垫可以编辑。 |
| 调音台接收的控制消息：REC（CC 17）、音效垫组（CC 0）、通道按钮（CC 20）、监听（CC 24）、静音（CC 27）、音效垫（CC 35）、音效垫颜色（CC 37） | console | - | no | 来自 RØDE 的帮助文章；依赖它们之前请先核实。 |
| 重复消息和 Note On/Off 的修复 | console | 1.0.6, 1.0.8 | n/a | |
| 用于 DAW 和 Stream Deck 的 MIDI 映射模板 | none | - | no | RØDE 只发布了操作指南文章。 |

## 11. RØDECaster Sync 和 Video

| 功能 | 官方在哪里提供 | 起始固件 | OpenStentor 现状 | 备注 |
|---|---|---|---|---|
| Sync 模式：一根 USB-C 线连到 RØDECaster Video CORE；共用九通道的调音台 | console | 1.7.3 | partial | 会显示 Sync 状态和视频通道；Sync 在控制台上打开。 |
| 扩展兼容 RØDECaster Video 和 Video S（需要它们的 1.4 固件） | console | 1.7.6 | no | |
| 无线与 Sync 同时使用时的自动静音修复 | console | 1.7.7 | n/a | |
| 视频音效垫（见第 5 节），REC 启动视频录制 | console | 1.7.3 | partial | 可以设置视频音效垫，见第 5 节。 |
| Scene Builder、ISO、switch-to 和场景音频项 | app | app 2.0.65 | out of scope | 不在范围内：属于视频产品。 |
| 用一个应用控制两台 RØDECaster | app | 1.3.4 | yes (sim) | 可以同时连接多台控制台。 |

## 12. Streamer X

| 功能 | 官方在哪里提供 | 起始固件 | OpenStentor 现状 | 备注 |
|---|---|---|---|---|
| 每个通道的直播混音和监听混音推子 | app | - | partial | 会显示直播混音预设，并且可以选择。 |
| 配置文件：Streaming、Presentation、Video Call、Gaming、Custom（保存在应用里） | app | app 2.0.62 | partial | 可以选择直播混音预设。你自己的混音配置保存在这台电脑上：某个输出正在播放的内容按名称保存，可在任何输出上恢复，恢复前会有一个问题说明将会改变什么；出厂配置不会复制。 |
| 每个通道的 APHEX 处理、幻象电源、乐器模式、无线配对 | app | - | no | |
| 音效垫的演示（Presentation）模式 | app | - | no | |
| Streamer X 的固件 | app | - | out of scope | 请使用官方的 RØDECaster App。 |

## 13. 耳机和监听画面（仅限调音台）

| 功能 | 官方在哪里提供 | 起始固件 | OpenStentor 现状 | 备注 |
|---|---|---|---|---|
| 主屏幕上的 Show 图标、录音入口、存储图标 | console | 1.0.0 | n/a | |
| Duo 耳机音量的 LED 环反馈 | console | 1.3.3 | n/a | |
| RØDECaster Duo 的耳机电平在开机时登记 | console | 1.5.0 | n/a | |
| 在第 2 组及以后预听声音音效垫（Duo） | console | 1.5.0 | n/a | |

## 14. 系统设置

| 功能 | 官方在哪里提供 | 起始固件 | OpenStentor 现状 | 备注 |
|---|---|---|---|---|
| 屏幕亮度 | both | 1.4.4 persistent | yes (sim) | |
| 按键 LED 亮度 | both | - | yes (sim) | |
| 调暗计时器 | console | - | yes (sim) | 可从固定的时间列表中选择。 |
| 主题 | console | - | partial | 主题编号在高级模式下显示。每个编号是什么样子并不清楚，所以不会更改。 |
| 电平显示样式（Default 或 Broadcast） | both | 1.0.0 | yes (sim) | |
| REC 键的行为 | console | 1.0.0 | yes (sim) | |
| 设备信息（序列号、固件、存储） | both | 1.0.0 | partial | 会显示固件、存储和构建的详细信息；序列号已隐藏。 |
| 恢复出厂设置（“Erase and Reset Device”） | both | 1.0.0 | out of scope | 应用版会重新安装固件（也用于退出 beta）。不在 OpenStentor 的范围内：会写入大量数据，而且有破坏性。 |
| 供电：30 W USB-C PD（15 V，2 A）；低功率警告 | console | 1.0.0 | n/a | |
| 电源键双击关机 | console | 1.0.6 | n/a | |
| 音频采样率、缓冲区、延迟、USB 通道数 | none | - | yes (sim) | 只读的诊断信息。 |
| 调音台名称 | both | - | partial | 调音台只发送它的型号（“RODECaster Pro II”），不发送别人给它起的名字，所以“设置”把它显示为型号。 |

## 15. 固件

| 功能 | 官方在哪里提供 | 起始固件 | OpenStentor 现状 | 备注 |
|---|---|---|---|---|
| 在调音台上更新固件（Wi-Fi 或以太网） | console | 1.0.0 | out of scope | 请使用控制台或官方的 RØDECaster App。 |
| 通过桌面应用经由 USB 更新固件 | app | 1.0.0 | out of scope | OpenStentor 提供指向官方工具的链接。 |
| Beta 通道（在 Device Information 里点按信息框大约十几次） | console | - | out of scope | |
| 通过应用里的恢复出厂设置，回到稳定版 | app | - | out of scope | |
| 对照最新发布版检查已安装的版本，并给出链接 | none | - | partial | OpenStentor 会显示固件状态，并打开更新程序的网址。 |
| 可以关闭可选的固件更新（RØDE Central） | app | app 2.0.110 | out of scope | |

## 16. 快捷方式和自动化

| 功能 | 官方在哪里提供 | 起始固件 | OpenStentor 现状 | 备注 |
|---|---|---|---|---|
| 通过 MIDI 控制 Stream Deck | none (help article) | - | partial | Stream Deck 可以运行 OpenStentor 的命令；它不经过 MIDI。 |
| 由音效垫触发的键盘快捷键和脚本 | none | - | partial | 音效垫通过 MIDI 绑定运行命令、声音和快捷键，可在“音效垫”页面或“设置”里设置。全局快捷键在桌面提供它们的地方可用（GNOME 48 及更新版本、KDE）。 |
| 命令行：`save-show`、`info` | none | - | yes (sim) | 不是官方功能。 |
| 系统托盘、开机自动启动、断开连接通知 | none | - | yes (sim) | 每种通知都有自己的开关。没有扩展，GNOME 就不显示通知区域的图标。 |
| macOS 和 Windows | app | - | partial | 两者都能在测试机器上安装并打开，但都还没有连接调音台使用过。 |

## 有意不照搬的内容

RØDECaster Studio（云端上传、账号登录）、CallMe 的订阅管理和付款、RØDE 账号注册，以及 RØDECaster Video 的视频部分，都不在范围内：它们依赖 RØDE 的在线服务，或者属于另一款产品。
