# 系统和处理器

所有系统上的应用和页面都是同一套。不同之处来自各个系统允许程序做什么，本页逐一列出。

`Builds` 工作流会编译并打包第一张表里的每一行。编译通过并不能证明它能用于调音台：到目前为止，只有 x86-64 上的 Linux 用真实的调音台试过。其他所有系统都在等待 [tests/15-platforms.md](tests/15-platforms.md) 里的检查。

## 目标平台

| 系统 | 处理器 | Rust target | 构建方式 |
|--------|-----------|-------------|-----------------|
| Linux，glibc 2.35 | x86-64 | `x86_64-unknown-linux-gnu` | 在 Ubuntu 22.04 上原生构建 |
| Linux，glibc 2.35 | ARM64 | `aarch64-unknown-linux-gnu` | 在 ARM 版 Ubuntu 22.04 上原生构建 |
| Linux，glibc 2.35 | ARMv7，硬件浮点 | `armv7-unknown-linux-gnueabihf` | 交叉编译，在 QEMU 下运行 |
| Linux，glibc 2.35 | RISC-V 64 | `riscv64gc-unknown-linux-gnu` | 交叉编译，在 QEMU 下运行 |
| Linux，glibc 2.35 | 带 SSE2 的 32 位 x86 | `i686-unknown-linux-gnu` | 交叉编译，在构建机器上运行 |
| Linux，musl | x86-64 和 ARM64 | Alpine 自己的 | 在 Alpine 3.24 中原生构建 |
| Linux，openSUSE Leap 16.0 和 Tumbleweed | x86-64 和 ARM64 | `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu` | 在 Leap 16.0 容器中构建 rpm，在 Leap 和 Tumbleweed 容器中试过，没有调音台 |
| Linux，RHEL 10 及其家族 | x86-64 和 ARM64 | `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu` | 在 AlmaLinux 10 容器中构建 rpm，在 AlmaLinux、Rocky Linux 和 CentOS Stream 容器中试过，没有调音台 |
| Linux，Alpine 3.24（apk） | x86-64 和 ARM64 | Alpine 自己的 | 由 musl 版本制作 apk，在 Alpine 容器中试过，没有调音台 |
| NixOS、Nix | x86-64 和 ARM64 | `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu` | 由 Nix 依据 `flake.nix` 构建，在装有 Nix 的机器和 NixOS 虚拟机中试过，没有调音台 |
| Flatpak | x86-64 和 ARM64 | `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu` | 在 Flatpak 沙盒中依据 `Cargo.lock` 构建，在该沙盒中试过，没有调音台 |
| Linux, Void (xbps) | x86-64 和 ARM64 | `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu` | 由 glibc 和 musl 压缩包制作 xbps，在 Void 容器中试过，没有调音台 |
| Linux, Slackware -current | x86-64 | `x86_64-unknown-linux-gnu` | 重新打包 glibc 压缩包的 SlackBuild（Slackware -current），只在容器中安装、升级和删除过 |
| Linux, Gentoo | x86-64 和 ARM64 | `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu` | 带有源代码 ebuild 和二进制 ebuild 的 overlay，没有试过 |
| Snap | x86-64 和 ARM64 | `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu` | 在 GitHub 上构建的 snapcraft 配方，在运行机器上安装并运行过，没有调音台 |
| Windows 10 和 11 | x86-64 | `x86_64-pc-windows-msvc` | 在 Windows Server 2025 上构建 |
| Windows 11 | ARM64 | `aarch64-pc-windows-msvc` | 在 Windows Server 2025 上交叉编译 |
| Windows 10 | 32 位 x86 | `i686-pc-windows-msvc` | 在 Windows Server 2025 上交叉编译 |
| macOS 12 及更高版本 | Apple 芯片和 Intel | 两种合在一个应用里 | 在 macOS 15 上构建 |
| FreeBSD 14 和 15 | x86-64 | `x86_64-unknown-freebsd` | 在各个版本的虚拟机中，生成 `.pkg` |
| FreeBSD 14 | ARM64 | `aarch64-unknown-freebsd` | 在 Linux 上交叉编译，安装在 ARM64 虚拟机中 |
| OpenBSD 8.0, NetBSD 11.1, DragonFly 6.4 | x86-64 | `x86_64-unknown-openbsd`, `-netbsd`, `-dragonfly` | 在虚拟机中，生成压缩包；这里失败不会影响其他部分 |
| Linux | POWER、IBM Z（大端序） | `powerpc64le-`、`s390x-unknown-linux-gnu` | 只由编译器检查，没有软件包 |

没有任何代码依赖 SSE、NEON 或内存中的字节顺序。32 位处理器需要 64 位原子指令，ARMv7 和奔腾之后的所有 x86 都有；ARMv6（Raspberry Pi 1 和 Zero）不受支持。

## 各系统上能用什么

“written”表示代码已经写好并能编译，但从未用调音台试过。

| 功能 | Linux | Windows | macOS | BSD |
|-|-------|---------|-------|-----|
| 调音台：推子、音效垫、设置、Show | 可用 | written | written | FreeBSD：已编写。其他：无法访问调音台，演示可用 |
| 插入和拔出 | 由系统通知 | 每秒查询一次 | 每秒查询一次 | FreeBSD：每两秒查找一次。其他：否 |
| 防卡死保护 | 守护程序或内核，打开之前会检查 | 见[下文](#freeze-protection) | 见下文 | FreeBSD：见下文。其他：没有调音台 |
| 多台调音台 | 支持 | 支持，连着两台时拒绝使用存储 | 与 Windows 相同 | FreeBSD：是，连接两台时拒绝使用存储。其他：否 |
| 音效垫存储和 SD 卡 | udisks | written | written | FreeBSD：已挂载时可用音效垫存储，不支持存储卡。其他：否 |
| 电平表 | PipeWire | WASAPI，written | Core Audio，written | 不支持 |
| 在电脑上录制调音台的声音 | PipeWire | 不支持 | 不支持 | 不支持 |
| 播放录音 | `pw-play` | 应用自己播放 | 应用自己播放 | 已安装时用 `pw-play` |
| 试听 | `pw-play` | 应用自己播放 | `afplay` | 已安装时用 `pw-play` |
| 把应用移到调音台的不同通道上 | 支持 | 只能在 Windows 设置里操作 | macOS 不提供 | 不支持 |
| 组合音源 | 支持 | 不支持 | 不支持 | 不支持 |
| MIDI 绑定 | ALSA | WinMM，written | Core MIDI，written | 不支持 |
| 自动化套接字、单实例 | Unix 套接字 | 命名管道 | Unix 套接字 | Unix 套接字 |
| WebSocket 和 OSC | 支持 | 支持 | 支持 | 支持 |
| 文件对话框 | zenity 或 kdialog | Windows | macOS | zenity 或 kdialog |
| 废纸篓 | freedesktop | 回收站 | 废纸篓 | freedesktop |
| 开机自动启动 | 桌面入口 | 注册表 `Run` 项 | launch agent | 桌面入口 |
| 通知区域的图标，用于没有窗口时保持运行 | 支持 | 不支持 | 不支持 | 不支持 |
| 桌面通知 | 桌面的服务 | 由 PowerShell 生成的 toast，没有按钮 | `osascript`，没有按钮 | 桌面的服务 |
| 全局键盘快捷键 | GlobalShortcuts 门户，桌面有它时可用 | 没有：页面给出要绑定的命令 | 没有：页面给出要绑定的命令 | GlobalShortcuts 门户，桌面有它时可用 |
| 音效垫播放的声音 | `pw-play`，输出到常用输出或调音台的一个通道 | 应用自己播放 | `afplay` | 已安装时用 `pw-play` |
| 音效垫按下的键盘快捷键 | RemoteDesktop 门户，桌面有它时可用 | 没有：页面会说明 | 没有：页面会说明 | RemoteDesktop 门户，桌面有它时可用 |
| 声音转换 | ffmpeg | ffmpeg | ffmpeg | ffmpeg |

## 防卡死保护

会话一旦打开，调音台就会发出它的更新，并等着电脑把它们取走。如果不再有任何东西去读，它的推子和按键就不再响应，直到重启。

在 Linux 上，这种情况已经观察到了。软件包安装的一个小型守护程序会一直读取，或者由内核自己通过一个启动参数来读；OpenStentor 在打开每台调音台之前，都会检查其中一种是否在读（[install.md](install.md#freeze-protection)）。

在 Windows 和 macOS 上：

- 已知：官方应用在那里运行，并且可以被关闭，而且这两个系统都没有类似 Linux 的那种设置；
- 未知：对于一个没有任何程序打开的厂商自定义接口，系统是否还会继续读取。微软和苹果都没有记录这一点，也没有试过；
- OpenStentor 的做法：第一次连接时会启动一个读取器，一直留到调音台被拔掉或者 OpenStentor 退出。重新连接、发送声音或者更换 Show，都不会让调音台没有读取器。退出则会，和退出官方应用一样。

检查项 E15-30 会解决这个问题。如果 OpenStentor 退出后调音台卡死，补救办法是让 OpenStentor 一直运行。

在 FreeBSD 上，`hidraw(4)` 只在其节点打开期间读取中断管道，第二次打开会被拒绝（`EBUSY`）。没有观察过调音台在无人读取时是否会卡死。OpenStentor 的做法与 Windows 和 macOS 相同：第一次连接会启动一个读取器，一直保留到调音台被拔出或 OpenStentor 退出，因此其间没有别的程序能打开该节点。检查 E15-72 可以回答这个问题。

## 调音台存储

调音台把它的音效垫存储和它的 SD 卡作为 USB 磁盘借给电脑。OpenStentor 根据它们的标识和文件夹来识别，绝不会碰其他任何磁盘。

- Linux：`lsblk` 和 `udisksctl`。
- Windows：通过 WMI 找到磁盘。然后用有文档记录的卷控制功能锁定并卸载它，如果还有程序打开着文件，这些操作就会失败。OpenStentor 不使用“弹出”：这个存储和控制接口、声卡属于同一个 USB 设备，Windows 会把它们全部关掉。这一步经过 Windows PowerShell；如果电脑的策略禁止 `Add-Type`（受限语言模式，S 模式的 Windows），就不能传输。
- FreeBSD：`geom disk list` 和 `mount -p`；见 [BSD](#bsd)。
- macOS：用 `diskutil`，并用 `system_profiler` 得到每个磁盘的 USB 标识。它没有给出信息时，就只靠名称和文件夹来识别 SD 卡。

只要这台电脑还在使用调音台的存储，调音台就不会把它收回去：OpenStentor 会先把它卸载，即使是之前运行的程序或系统挂载了它，也一样；卸载不了时会询问。macOS 会以可写方式挂载 SD 卡；OpenStentor 在读取之前，会把它重新以只读方式挂载。Windows 做不到这一点：在那里，复制期间这张卡对其他程序仍然是可写的，OpenStentor 只读取它。

连着两台调音台时，Windows 和 macOS 会拒绝使用任何存储，直到在那里试过为止：见 [architecture/consoles.md](architecture/consoles.md#what-each-system-provides)。

### 弹出 SD 卡

当存储卡借给电脑、并且没有复制在进行时，“录音”页会提供“弹出存储卡”。只能弹出 SD 卡，永远不会弹出音效垫存储。Linux：先 `udisksctl unmount`，再 `udisksctl power-off`；系统回答“忙”时，OpenStentor 会说出在卡上有文件的程序。macOS：`diskutil eject`。Windows：Shell 的“弹出”动作，然后等待十秒。之后存储卡会交还给调音台，而且绝不会往卡里写任何东西。

### 存储卡状态

录音上方的一行说明还剩多少空间；当电脑拿到存储卡时，还说明它不用写入就能读到的内容：文件系统、分区的大小、写保护开关，以及引导扇区里的“未正常关闭”和“错误”标志。只有在系统允许用户读取磁盘、并且没有程序以写入方式挂载存储卡时才会读取引导扇区；否则这一行依据调音台的报告。大小的比较允许 15 % 的误差。

## 电平表

在 Linux 上，声卡会给出 USB 产品 ID 和通道布局。Windows 和 macOS 只给出名称，所以是根据名称里的 `RODECaster` 来识别调音台的，Chat 设备除外。使用 20 通道的多轨设备时，每个推子都有自己的电平表；使用立体声设备时，只有主混音有。Windows 上的多轨设备可能需要官方驱动；这一点没有检查过。

在应用可以监听某个声音设备之前，macOS 会先询问用户。

## 应用的声音

- Linux：OpenStentor 通过 PipeWire 移动应用。
- Windows：用户可以在“设置”，“系统”，“声音”，“音量合成器”里给每个应用指定自己的输出，Windows 会记住它。没有任何有文档记录的接口可以让程序来做这件事。
- macOS：整台电脑只有一个输出。只有自带声音设置的应用才能使用别的设备。要做得更多，需要一个虚拟声音驱动；OpenStentor 不安装这样的驱动。

`openstentor_computer::system::ROUTING` 保存着这些说明、操作步骤和设置页面的地址，供“电脑”页面显示。

## 提供给其他软件的通道

在 Windows 和 macOS 上，RØDE 的驱动把调音台的通道作为设备提供出去。在 Linux 上，开关“将每个通道提供给其他软件”（“电脑”页面“虚拟通道”标签页的底部）会为主混音和每个有音源的推子各建一个虚拟麦克风，例如“RØDECaster: Alice”，每个对应一个 `pw-loopback` 进程；需要 `pw-loopback`。已写好，还没有在 OBS 或 DAW 里试过。

### 虚拟通道

被提供出去的[虚拟通道](https://github.com/BaptGosse/OpenStentor/blob/main/docs/virtual-channels.md)是一个独立的来源，不依赖上面的开关。Windows 和 macOS 只允许驱动程序添加麦克风，而 OpenStentor 不安装驱动：它每两秒查找一次虚拟线缆（CABLE Input、BlackHole、Loopback Audio、Soundflower），把每个被提供的通道播放进去；另一个程序选择线缆的另一端。线缆必须运行在 48 kHz。没有 Windows 或 macOS 电脑就写好了，从未试过。

## 绘制窗口

显卡通过 OpenGL 绘制窗口（ES 2.0 就够了）。如果做不到，OpenStentor 会自动改用软件渲染器重新启动。在老显卡上、在虚拟机里、通过远程桌面，或者 OpenGL 本身是模拟出来的情况下（那样比软件渲染器还慢），请直接选择软件渲染器：

```
openstentor --renderer software
```

`--renderer gpu` 禁止回退。变量 `SLINT_BACKEND`（`winit-software`、`winit-femtovg`）效果相同，并且会关闭自动回退。

## BSD

每个 BSD 文件都在虚拟机里试过，没有连接调音台：安装、用 `--version` 启动、用模拟调音台且无显卡绘制每个页面、更新、卸载（`.github/workflows/bsd.yml`）。没有任何 BSD 见过真实的调音台。

### FreeBSD

调音台通过 `hidraw(4)` 连接，依据 FreeBSD 15 的 `sys/dev/hid/hidraw.c` 阅读所得。

- 必须加载模块 `hidraw`（`kldload hidraw`）。14.2 及以后的内核包含 HID 堆栈的 USB 部分（`usbhid`）；更早的版本没有查看过。
- `/dev/hidrawN` 只能打开一次（第二次打开返回 `EBUSY`），属于 root、`operator` 组，权限 0600。软件包创建 `openstentor` 组，并用一条 `devd` 规则把厂商为 `19f7` 的节点交给它。一个脚本对机器启动时已存在的节点做同样的事（[install.md](install.md#freebsd)）。
- 报告的读写方式与 Linux 相同：每个报告一次 `read(2)`，写入的第一个字节是报告编号。写往调音台的内容就是 Linux 上的那些，出自同一段代码，顺序和节奏都一样。
- 当写入的字节数超过输出报告所能容纳的（`ENOBUFS`），或接口没有中断输出管道（`ENODEV`）时，FreeBSD 在发送之前就拒绝写入；它不会像 Linux 那样退回到控制传输。这时调音台什么也收不到，OpenStentor 会说明这一点。
- 调音台来自设备树（`sysctl dev.hidraw dev.hidbus dev.usbhid`）：USB 标识、序列号、版本和端口。读取报告描述符需要 `ioctl`，所以不读取：只识别表中的 USB 标识，显示多个 HID 接口的 USB 设备会被拒绝，而不是靠猜。`/dev` 里的节点每两秒查看一次。拔出会使读取以 `EIO` 结束；调音台回来时 OpenStentor 会重新连接。
- 音效垫存储：在已挂载时使用，由你（`mount -t msdosfs`）或你的桌面挂载。OpenStentor 从不挂载磁盘，从不格式化磁盘，只卸载交给它的那个卷（`umount`，需要相应权限）。磁盘靠 `geom disk list` 里的描述和它的文件夹识别，从不靠 USB 标识：连接两台调音台时拒绝使用存储。SD 卡是 exFAT，FreeBSD 只能通过 port 读取，而且它不给出卷标：不提供。
- 声音：安装了 PipeWire 时，试听和音效垫的声音通过 `pw-play` 播放。电平表、录制调音台的声音以及在通道之间移动应用，需要 PipeWire 在 Linux 上才通过 ALSA 提供的信息：页面会提示此系统不支持。PipeWire 的 OSS 插件没有试过。
- 文件夹、回收站、通知和门户遵循 freedesktop 的约定，桌面提供 D-Bus 时通过它实现。

### OpenBSD、NetBSD 和 DragonFly

它们可以编译，窗口能用模拟调音台打开（`openstentor --demo`）。调音台本身不提供；应用会提示“这个系统暂时还无法访问调音台。”没有动手实现，因为猜错会写到真实的调音台上：

- OpenBSD 和 NetBSD（`sys/dev/usb/uhid.c`、`sys/dev/hid/uhid.c`）为接口的每个报告编号挂一个 `uhid` 节点。调音台用了四个（1 到 4）：传输层要打开四个节点，并且写入时不带报告编号，由节点自己加上。这些都没有试过，而且没有 `ioctl` 就无从得知哪个节点对应哪台调音台。
- DragonFly 沿用 FreeBSD 以前的 `uhid(4)`，这里没有阅读过。

## 代码在哪里

`crates/device/src/platform`、`app/src/platform` 和 `crates/computer/src/system` 里，每个系统一个文件，各个文件里的条目都相同。增加一个新系统，就是在那里增加一个新文件；其余的代码从不询问自己运行在哪个系统上。某个系统缺少的功能，是一个错误，它的文字会由界面显示出来。
