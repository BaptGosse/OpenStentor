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
| Linux, Mageia 10 | x86-64 和 ARM64 | `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu` | Fedora 的 rpm，在 Mageia 10 容器中试过，没有调音台 |
| Snap | x86-64 和 ARM64 | `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu` | 在 GitHub 上构建的 snapcraft 配方，在运行机器上安装并运行过，没有调音台 |
| Windows 10 和 11 | x86-64 | `x86_64-pc-windows-msvc` | 在 Windows Server 2025 上构建 |
| Windows 11 | ARM64 | `aarch64-pc-windows-msvc` | 在 Windows Server 2025 上交叉编译 |
| Windows 10 | 32 位 x86 | `i686-pc-windows-msvc` | 在 Windows Server 2025 上交叉编译 |
| macOS 12 及更高版本 | Apple 芯片和 Intel | 两种合在一个应用里 | 在 macOS 15 上构建 |
| FreeBSD、NetBSD | x86-64 | `x86_64-unknown-freebsd`、`x86_64-unknown-netbsd` | 只由编译器检查，没有软件包 |
| Linux | POWER、IBM Z（大端序） | `powerpc64le-`、`s390x-unknown-linux-gnu` | 只由编译器检查，没有软件包 |

没有任何代码依赖 SSE、NEON 或内存中的字节顺序。32 位处理器需要 64 位原子指令，ARMv7 和奔腾之后的所有 x86 都有；ARMv6（Raspberry Pi 1 和 Zero）不受支持。

## 各系统上能用什么

“written”表示代码已经写好并能编译，但从未用调音台试过。

| 功能 | Linux | Windows | macOS | BSD |
|-|-------|---------|-------|-----|
| 调音台：推子、音效垫、设置、Show | 可用 | written | written | 无法访问调音台；演示模式可用 |
| 插入和拔出 | 由系统通知 | 每秒查询一次 | 每秒查询一次 | 不支持 |
| 防卡死保护 | 守护程序或内核，打开之前会检查 | 见[下文](#freeze-protection) | 见下文 | 不适用 |
| 多台调音台 | 支持 | 支持，连着两台时拒绝使用存储 | 与 Windows 相同 | 不支持 |
| 音效垫存储和 SD 卡 | udisks | written | written | 不支持 |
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

## 调音台存储

调音台把它的音效垫存储和它的 SD 卡作为 USB 磁盘借给电脑。OpenStentor 根据它们的标识和文件夹来识别，绝不会碰其他任何磁盘。

- Linux：`lsblk` 和 `udisksctl`。
- Windows：通过 WMI 找到磁盘。然后用有文档记录的卷控制功能锁定并卸载它，如果还有程序打开着文件，这些操作就会失败。OpenStentor 不使用“弹出”：这个存储和控制接口、声卡属于同一个 USB 设备，Windows 会把它们全部关掉。这一步经过 Windows PowerShell；如果电脑的策略禁止 `Add-Type`（受限语言模式，S 模式的 Windows），就不能传输。
- macOS：用 `diskutil`，并用 `system_profiler` 得到每个磁盘的 USB 标识。它没有给出信息时，就只靠名称和文件夹来识别 SD 卡。

只要这台电脑还在使用调音台的存储，调音台就不会把它收回去：OpenStentor 会先把它卸载，即使是之前运行的程序或系统挂载了它，也一样；卸载不了时会询问。macOS 会以可写方式挂载 SD 卡；OpenStentor 在读取之前，会把它重新以只读方式挂载。Windows 做不到这一点：在那里，复制期间这张卡对其他程序仍然是可写的，OpenStentor 只读取它。

连着两台调音台时，Windows 和 macOS 会拒绝使用任何存储，直到在那里试过为止：见 [architecture/consoles.md](architecture/consoles.md#what-each-system-provides)。

## 电平表

在 Linux 上，声卡会给出 USB 产品 ID 和通道布局。Windows 和 macOS 只给出名称，所以是根据名称里的 `RODECaster` 来识别调音台的，Chat 设备除外。使用 20 通道的多轨设备时，每个推子都有自己的电平表；使用立体声设备时，只有主混音有。Windows 上的多轨设备可能需要官方驱动；这一点没有检查过。

在应用可以监听某个声音设备之前，macOS 会先询问用户。

## 应用的声音

- Linux：OpenStentor 通过 PipeWire 移动应用。
- Windows：用户可以在“设置”，“系统”，“声音”，“音量合成器”里给每个应用指定自己的输出，Windows 会记住它。没有任何有文档记录的接口可以让程序来做这件事。
- macOS：整台电脑只有一个输出。只有自带声音设置的应用才能使用别的设备。要做得更多，需要一个虚拟声音驱动；OpenStentor 不安装这样的驱动。

`openstentor_computer::system::ROUTING` 保存着这些说明、操作步骤和设置页面的地址，供“电脑”页面显示。

## 绘制窗口

显卡通过 OpenGL 绘制窗口（ES 2.0 就够了）。如果做不到，OpenStentor 会自动改用软件渲染器重新启动。在老显卡上、在虚拟机里、通过远程桌面，或者 OpenGL 本身是模拟出来的情况下（那样比软件渲染器还慢），请直接选择软件渲染器：

```
openstentor --renderer software
```

`--renderer gpu` 禁止回退。变量 `SLINT_BACKEND`（`winit-software`、`winit-femtovg`）效果相同，并且会关闭自动回退。

## 代码在哪里

`crates/device/src/platform`、`app/src/platform` 和 `crates/computer/src/system` 里，每个系统一个文件，各个文件里的条目都相同。增加一个新系统，就是在那里增加一个新文件；其余的代码从不询问自己运行在哪个系统上。某个系统缺少的功能，是一个错误，它的文字会由界面显示出来。
