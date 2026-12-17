# 安装 OpenStentor

**这是测试版（0.3.0）。** 安装包已经发布，但只有很少的功能在真实的调音台上得到确认，Windows、macOS 和 BSD 的文件只在测试机器上打开过，没有连接调音台。请不要第一次就在直播中使用，并先备份你的设置。最简单的方式是使用下面介绍的 rpm、deb 或 Arch 软件源：OpenStentor 会随系统一起更新。所有文件也都在[版本页面](https://github.com/BaptGosse/OpenStentor/releases)。

下面分别介绍 [Windows](#windows)、[macOS](#macos)、[FreeBSD](#freebsd)、[OpenBSD、NetBSD 和 DragonFly](#openbsd-netbsd-and-dragonfly) 和 Linux。各个系统上哪些功能可用，见 [platforms.md](platforms.md)。

## 文件名

每个版本，每种系统和处理器各有一个文件。文件名的格式永远不变，这样下载按钮可以根据系统和处理器自动算出来：

| 系统 | 处理器 | 首选文件 | 其他文件 |
|------|--------|----------|----------|
| Windows 10、11 | x86-64 | `openstentor-<version>-windows-x86_64.msi` | `openstentor-<version>-windows-setup.exe`，适用于任何处理器；`openstentor-<version>-windows-x86_64-portable.exe` 和 `openstentor-<version>-windows-x86_64.zip`，无需安装 |
| Windows 11 | ARM64 | `openstentor-<version>-windows-aarch64.msi` | 同一个 `-windows-setup.exe`；`-windows-aarch64-portable.exe` 和 `-windows-aarch64.zip` |
| Windows 10 | 32 位 x86 | `openstentor-<version>-windows-i686.msi` | 同一个 `-windows-setup.exe`；`-windows-i686-portable.exe` 和 `-windows-i686.zip` |
| Windows 10、11 | 三种都适用 | `openstentor-<version>-windows.msixbundle`，签名之后才提供 | 旁边的 `openstentor-<version>-windows.appinstaller` |
| macOS 12 及更高版本 | Apple 芯片和 Intel | `openstentor-<version>-macos-universal.dmg` | |
| FreeBSD 14 | x86-64 | `openstentor-<version>-freebsd14-amd64.pkg` | |
| FreeBSD 14 | ARM64 | `openstentor-<version>-freebsd14-aarch64.pkg` | |
| FreeBSD 15 | x86-64 | `openstentor-<version>-freebsd15-amd64.pkg` | |
| OpenBSD, NetBSD, DragonFly | x86-64 | `openstentor-<version>-openbsd-x86_64.tar.gz` | 用 `-netbsd-` 和 `-dragonfly-` 代替 `-openbsd-` |
| Linux，glibc 2.35 及更高版本 | x86-64 | `OpenStentor-<version>-x86_64.AppImage` | `openstentor_<version>_amd64.deb`、`openstentor-<version>-1.*.x86_64.rpm`、`openstentor-<version>-linux-x86_64.tar.gz`、`openstentor-<version>-1-x86_64.pkg.tar.zst` |
| Linux，glibc 2.35 及更高版本 | ARM64 | `OpenStentor-<version>-aarch64.AppImage` | `openstentor_<version>_arm64.deb`、`openstentor-<version>-1.*.aarch64.rpm`、`openstentor-<version>-linux-aarch64.tar.gz`、`openstentor-<version>-1-aarch64.pkg.tar.zst` |
| Linux，glibc 2.35 及更高版本 | ARMv7，带硬件浮点 | `openstentor_<version>_armhf.deb` | `openstentor-<version>-linux-armv7.tar.gz` |
| Linux，glibc 2.35 及更高版本 | RISC-V 64 | `openstentor_<version>_riscv64.deb` | `openstentor-<version>-linux-riscv64.tar.gz` |
| Linux，glibc 2.35 及更高版本 | 32 位 x86 | `openstentor_<version>_i386.deb` | `openstentor-<version>-linux-i686.tar.gz` |
| Linux，musl（Alpine 3.24 及更高版本） | x86-64 | `openstentor-<version>-linux-musl-x86_64.tar.gz` | |
| Linux，musl（Alpine 3.24 及更高版本） | ARM64 | `openstentor-<version>-linux-musl-aarch64.tar.gz` | |

`<version>` 前面没有 `v`。Linux 的压缩包里有一个 `usr` 文件夹，要解压到根目录：`sudo tar -xzf openstentor-<version>-linux-<processor>.tar.gz -C /`。

## Windows

OpenStentor 只为 Windows 10 和 11 构建：Rust 从 1.78 起要求 Windows 10，而且这个程序从未在更旧的系统上试过。

有三种安装方式，外观和结果都一样：

- **`.msi`**（推荐）：打开它，按向导操作。向导会询问安装文件夹，询问是否在开始菜单和桌面上添加快捷方式、是否让 `openstentor` 命令在新终端中可用，最后还会提示打开 OpenStentor。向导使用 Windows 的语言：英语、法语、德语、西班牙语、意大利语、荷兰语、俄语、简体中文和丹麦语。旧版本（包括 0.1.0）会被替换，“已安装的应用”里只保留一个条目。
- **`-windows-setup.exe`**：一个文件适用于三种处理器。它会选出合适的 MSI，以同样的语言显示同样的页面，并完成安装。卸载同样在“已安装的应用”里进行，和 MSI 一样，那里只留下 MSI 这一个条目。它的体积约为 MSI 的三倍，因为三个 MSI 都在里面。

另有两种无需安装，适合 U 盘或不能安装软件的电脑：

- **便携版程序**，`openstentor-<version>-windows-<processor>-portable.exe`：只有一个文件，不想要别的时选它。在它所在的位置直接打开。它把设置、Show、录音和缓存保存在自己旁边的 `OpenStentor-data` 文件夹里，不会向 `%APPDATA%`、`%LOCALAPPDATA%` 或注册表写入任何内容。如果无法写入那里（只读磁盘、Program Files），它会说明，并改用通常的文件夹。它不能随 Windows 启动，它的通知会显示为 Windows PowerShell，而且因为没有签名，Windows 会像对其他文件一样拦截它（见下文）。
- **`.zip`**：解压到任意位置，打开 `OpenStentor.exe`；其中也有命令行程序 `bin\openstentor.exe`。它和 MSI 一样使用 `%APPDATA%\openstentor`，除非 `OpenStentor.exe` 旁边有一个名为 `OpenStentor-data` 的文件夹：创建一个，它也就成了便携版，命令行程序会跟随这个文件夹。

静默安装，适用于脚本和成批的电脑：

```
msiexec /i openstentor-<version>-windows-x86_64.msi /qn
msiexec /i openstentor-<version>-windows-x86_64.msi /qn DESKTOPSHORTCUT=1 STARTMENUSHORTCUT=0 ADDTOPATH=0 INSTALLFOLDER="D:\OpenStentor"
openstentor-<version>-windows-setup.exe /VERYSILENT /SUPPRESSMSGBOXES /TASKS="desktop,startmenu,path" /DIR="D:\OpenStentor"
msiexec /x openstentor-<version>-windows-x86_64.msi /qn
```

卸载 OpenStentor 绝不会删除你的 Show、声音和设置：它们仍保存在 `%APPDATA%\openstentor` 中，向导会在删除任何内容之前说明这一点。

这些文件还没有签名：Windows 会显示“Windows 已保护你的电脑”，请选择“更多信息”，再选择“仍要运行”。

**MSIX。** `.msixbundle` 是 Microsoft Store 以及 Windows 11 中“安装”按钮所用的格式。签名之前不会提供给任何人，因为 Windows 会拒绝未签名或由陌生人签名的包。
一旦有了证书（密钥 `MSIX_CERTIFICATE` 和 `MSIX_CERTIFICATE_PASSWORD`，变量 `MSIX_IDENTITY_NAME` 和 `MSIX_PUBLISHER`），这个包就会被签名，并附带一个由网站提供的 `.appinstaller`；双击它就会安装这个包并保持更新。在 Store 里，由 Microsoft 签名。与 MSI 相比有这些变化：

| | MSI、setup、zip | MSIX |
|-|-----------------|------|
| 程序所在位置 | `C:\Program Files\OpenStentor` | `C:\Program Files\WindowsApps`，只读 |
| Show、声音、资料库 | `%APPDATA%\openstentor` | `Documents\openstentor`，这样删除包时它们会保留 |
| 设置和缓存 | `%APPDATA%`、`%LOCALAPPDATA%` | 同样的文件夹，但归该包私有，随包一起删除 |
| 登录时启动 | 注册表的 `Run` 键 | 该包的启动任务（设置、应用、启动） |
| `openstentor` 命令 | `PATH` | 一个执行别名，不修改 `PATH` |

MSIX 第一次运行时，会把 `%APPDATA%\openstentor` 里的 Show 和资料库复制到 `Documents\openstentor`，原件留在原处。两种格式可以并排安装；只保留一种即可。

转换声音需要 ffmpeg：`winget install Gyan.FFmpeg`。

## macOS

打开 `.dmg`，把 OpenStentor 拖到“应用程序”文件夹。这个应用还没有经过公证：第一次打开时，macOS 会拒绝运行；请进入“系统设置”，选择“隐私与安全性”，然后点按“仍要打开”。

电平表监听的是调音台的 USB 音频，所以 macOS 会请求使用麦克风的权限。什么都不会被录下来，也不会被发送出去；拒绝的话，除了电平表，其余功能都照常使用。转换声音需要 ffmpeg：`brew install ffmpeg`。

## FreeBSD

选择与你的版本对应的 `.pkg`，14 或 15：软件包只能安装在它所针对的版本上。

```
sudo pkg add ./openstentor-<version>-freebsd14-amd64.pkg
sudo pkg install libxkbcommon dejavu ffmpeg pipewire
```

它会创建 `openstentor` 组。要连接调音台，先加载驱动，加入这个组，再让规则把调音台交给它。已插上的调音台会自动获得该组；脚本用于机器启动时就已经在的调音台：

```
sudo kldload hidraw
sudo sysrc -f /boot/loader.conf hidraw_load=YES
sudo pw groupmod openstentor -m "$USER"
sudo sysrc openstentor_hidraw_enable=YES
sudo service devd restart
sudo service openstentor_hidraw start
```

重新登录，让组生效。如果 OpenStentor 提示无权打开调音台，它的页面上有同样的步骤。窗口需要一种字体、一个 X11 或 Wayland 会话和 `libxkbcommon`；转换声音需要 ffmpeg，试听需要 `pw-play`。你挂载了音效垫存储（例如 `sudo mount -t msdosfs /dev/da0s1 /mnt`）或桌面替你挂载时，才会用到它；OpenStentor 从不挂载或格式化磁盘。在虚拟机里试过，没有连接调音台：[platforms.md](platforms.md#freebsd)。

## OpenBSD、NetBSD 和 DragonFly

在根目录解压压缩包，文件会放进 `/usr/local`：`sudo tar -xzf openstentor-<version>-openbsd-x86_64.tar.gz -C /`。窗口需要一种字体、libxkbcommon 和一个 X11 会话。这些系统只能用模拟调音台打开界面（`openstentor --demo`）：它们无法访问调音台，原因见 [platforms.md](platforms.md#openbsd-netbsd-and-dragonfly)。在虚拟机里试过，没有连接调音台。

## Linux

目标：从下载到连上调音台，只要两分钟。分两步：

1. 安装软件包（下面有简短的做法）；
2. 接上调音台，启动 OpenStentor。

AppImage 和 Flatpak 还要多做第三步，见[防卡死保护](#freeze-protection)。

软件包在[发布页面](https://github.com/BaptGosse/OpenStentor/releases)。Fedora、Debian、Ubuntu 和 Arch 还有[软件源](#repositories)：添加一次，之后系统就会把 OpenStentor 和其他软件一起更新。每个文件都列在 `SHA256SUMS` 里，并附带构建来源证明（build provenance attestation）：

```
sha256sum -c SHA256SUMS --ignore-missing
gh attestation verify <file> --repo BaptGosse/OpenStentor
```

## 软件源

每个系统只需两条命令，之后用 `dnf upgrade`、`apt upgrade` 或 `pacman -Syu` 就能让 OpenStentor 保持最新。软件源都有签名。项目密钥的指纹如下，信任它之前请先核对：

```
81F9713FF802032E525D7450016A27829811841F
```

软件源里的包都叫 `openstentor`。软件源的配置文件很小：地址和密钥放在随应用一起安装的 `openstentor-release` 包里，所以以后地址或密钥有变动，会通过一次普通更新送到你手上。构建和发布的方式见 [repositories.md](repositories.md)。

### Fedora、Nobara、Bazzite 和其他 rpm 系统（x86-64、ARM64）

```
sudo dnf config-manager addrepo --from-repofile=https://openstentor.baptgosse.eu/rpm/openstentor.repo
sudo dnf install openstentor
```

第一次运行时，`dnf` 会显示密钥及其指纹，并询问是否导入：请和上面的指纹核对。在 dnf 4（Fedora 40 及更早版本，Red Hat 系）上，第一条命令是 `sudo dnf config-manager --add-repo https://openstentor.baptgosse.eu/rpm/openstentor.repo`。在 Silverblue、Kinoite 和 Bazzite 上：`sudo curl -fsSLo /etc/yum.repos.d/openstentor.repo https://openstentor.baptgosse.eu/rpm/openstentor.repo && rpm-ostree install openstentor`，然后重启。

不安装任何东西，也可以检查密钥：`curl -fsSL https://openstentor.baptgosse.eu/rpm/openstentor.asc | gpg --show-keys --fingerprint`。

卸载：`sudo dnf remove openstentor openstentor-release`。密钥仍留在 rpm 数据库里；要把它也删掉，先用 `rpm -qa gpg-pubkey --qf '%{NAME}-%{VERSION}-%{RELEASE} %{SUMMARY}\n'` 找到它，再把它的名字交给 `sudo rpm -e`。

### Debian、Ubuntu、Mint、Pop!_OS（amd64、arm64、armhf、riscv64、i386）

```
sudo curl -fsSL --create-dirs -o /etc/apt/keyrings/openstentor.gpg https://openstentor.baptgosse.eu/deb/openstentor.gpg -o /etc/apt/sources.list.d/openstentor.sources https://openstentor.baptgosse.eu/deb/openstentor.sources
sudo apt update && sudo apt install openstentor
```

这把密钥只用于这个软件源（在 `.sources` 文件里用 `Signed-By` 指定），绝不使用 `apt-key`。如果没有 `curl`，用 `sudo apt install curl` 安装。检查密钥：`gpg --show-keys --fingerprint /etc/apt/keyrings/openstentor.gpg`。

卸载：`sudo apt purge openstentor openstentor-release`。如果从来没有安装过 `openstentor-release`，还要执行 `sudo rm /etc/apt/sources.list.d/openstentor.sources /etc/apt/keyrings/openstentor.gpg`。

### Arch、Manjaro、EndeavourOS（x86-64、ARM64）

```
curl -fsSL https://openstentor.baptgosse.eu/arch/openstentor.asc | sudo pacman-key --add - && sudo pacman-key --lsign-key 81F9713FF802032E525D7450016A27829811841F && sudo pacman -U https://openstentor.baptgosse.eu/arch/openstentor-release.pkg.tar.zst
printf '\n[openstentor]\nInclude = /etc/pacman.d/openstentor-mirrorlist\n' | sudo tee -a /etc/pacman.conf >/dev/null && sudo pacman -Syu openstentor
```

第一条命令只信任你给出指纹的那把密钥：如果下载到的是另一把，命令会失败。软件包不能修改 `pacman.conf`，所以这里只让它指向 `/etc/pacman.d/openstentor-mirrorlist`，这个文件归 `openstentor-release` 所有，也由它更新。

卸载：`sudo pacman -Rns openstentor openstentor-release`，删掉 `/etc/pacman.conf` 里 `[openstentor]` 的那两行，然后执行 `sudo pacman-key --delete 81F9713FF802032E525D7450016A27829811841F`。

### 其他发行版

AppImage、压缩包、Nix 和 Flatpak：见后面几节。

## 各发行版的简短做法

下表安装的是你自己下载的一个文件，它不会自动更新。如果你的系统有软件源，优先用上面的软件源。

| 发行版 | 命令 |
|--------|------|
| Fedora、Nobara、Bazzite（RPM） | `sudo dnf install ./openstentor-<version>-1.*.rpm` |
| Fedora Silverblue、Kinoite、Bazzite | `rpm-ostree install ./openstentor-<version>-1.*.rpm`，然后重启 |
| Debian、Ubuntu、Mint、Pop!_OS | `sudo apt install ./openstentor_<version>_amd64.deb`（ARM 上用 `arm64`） |
| Arch、Manjaro、EndeavourOS | `sudo pacman -U ./openstentor-<version>-1-x86_64.pkg.tar.zst`（ARM 上用 `aarch64`） |
| NixOS | 见 [Nix](#nix) |
| 其他任何发行版 | AppImage：`chmod +x OpenStentor-<version>-x86_64.AppImage && ./OpenStentor-<version>-x86_64.AppImage` |
| Alpine、postmarketOS | `sudo apk add fontconfig libxkbcommon mesa-gles ffmpeg pipewire-tools udisks2 xdg-utils zenity`，然后解压 `linux-musl` 压缩包 |
| 不可变系统或只能用沙盒的系统 | Flatpak，有一些限制：见 [Flatpak](#flatpak) |

RPM 和 deb 会自动带上它们运行时需要的工具。AppImage、Flatpak 和 Nix（在 NixOS 之外）则需要在主机上装好下面列出的工具。

应用支持九种语言。中文界面需要系统里有包含汉字的字体：大多数桌面系统已经自带，软件包只会建议安装。没有这样的字体时，中文字符可能显示为空方块：请安装一个，例如 Noto Sans CJK。

## 从使用旧名称的版本升级

这个应用在第一个公开版本之前叫 OpenCaster。 <!-- FORMER name -->

1. 安装 OpenStentor。它的 rpm、deb 和 Arch 包会自动卸载旧名称的包；在 Windows 上，新的 `.msi` 会替换旧的。在 macOS 上，请把旧应用拖进废纸篓。
2. 如果旧版本是手动安装的，请在源代码目录里运行 `packaging/linux/remove-former.sh`，一次用 `sudo`，处理整个系统的文件，一次不用，处理你主目录里的文件。它会列出清单并询问你。新旧两个版本可以暂时同时装着：两个守护程序读取同一台调音台，并不会出问题。
3. 在不需要用调音台的时候，拔掉调音台再重新插上：旧的守护程序就在这时结束。调音台连着的时候，不要手动停掉它。

OpenStentor 第一次启动时，会复制旧版本的 Show、设置和状态，原件留在原处。旧版本保存的 Show、面板（board）和语音预设，它都能打开。旧的辅助程序设置的内核参数仍然有效：`openstentor-protect` 认得它。有两样东西不会带过来：“登录时启动”，要在设置里重新打开；以及在“电脑”页面上创建的麦克风音源，它们还能继续用，但不再出现在列表里（对应 `~/.config/pipewire/pipewire.conf.d` 里的 `60-*.conf` 文件，需要手动删除）。

## 运行时工具

OpenStentor 会调用下面这些程序；原生软件包依赖它们。

| 工具 | 软件包（Fedora / Debian / Arch） | 用途 |
|------|----------------------------------|------|
| `ffmpeg` | ffmpeg-free 或 ffmpeg / ffmpeg / ffmpeg | 转换录音和音效垫的声音 |
| `pw-dump`、`pw-record`、`pw-play` | pipewire-utils / pipewire-bin / pipewire | 调音台的音频设备和电平表 |
| `udisksctl` | udisks2 / udisks2 / udisks2 | 挂载调音台的存储 |
| `zenity` 或 `kdialog` | zenity 或 kdialog | 文件对话框 |
| `xdg-open` | xdg-utils | 打开链接和文件夹 |

## 访问调音台（udev）

软件包会安装 `70-openstentor.rules`，它给调音台的 `hidraw` 节点打上 `uaccess` 标记，这样已登录的用户不必成为 root 也能打开它。软件包安装后立刻生效，对已经插着的调音台也一样。使用 AppImage 和 Flatpak 时，要手动安装一次：

```
sudo install -Dm644 70-openstentor.rules /etc/udev/rules.d/70-openstentor.rules
sudo udevadm control --reload-rules
```

（这个文件在源代码的 `packaging/linux/` 里，在 Flatpak 里则位于 `share/openstentor/udev/`。）

## 防卡死保护

程序一旦和调音台通信过，调音台就会把每一次变化报告给电脑，并一直等到报告被读走。如果不再有任何东西去读它的控制接口，它就会一直等下去：推子和按键不再响应，直到调音台重启。所以必须有程序一直在读。

### 守护程序

软件包会安装它，不需要任何设置：不用输命令，不用重启，也不用改启动参数。

1. `openstentor-guard` 是一个很小的程序，只做一件事：读取一台调音台的控制接口，并把读到的一切丢掉。它从不向调音台写入。
2. 只要插上一台 RØDE 调音台，不管是什么型号、什么 USB 模式，udev 规则就会把它作为服务启动：`openstentor-guard@hidraw12.service`，每台调音台一个。
3. Linux 会给每个程序一份各自的调音台数据，所以守护程序不会从 OpenStentor 那里拿走任何东西。两次报告之间它处于休眠状态，不靠定时器。
4. 它运行时没有 root 的任何权限：没有网络，只能访问一个设备，而且是只读。
5. 打开调音台之前，OpenStentor 会检查是否有守护程序在监听这一台调音台，或者内核在监听（见下文）。否则它不会打开，并说明该怎么做。
6. 调音台拔掉时守护程序才会结束，绝不会提前结束：更新不会重启它，卸载软件包也不会停止它。

它每一步依据的是什么：[docs/architecture/freeze-guard.md](architecture/freeze-guard.md)。

检查是否生效：

```
openstentor info                                  # Protection:  active（守护程序正在监听调音台）
systemctl list-units 'openstentor-guard@*'        # 每台调音台一行，active (running)
```

要移除它，请卸载软件包，然后把调音台拔下来一次。如果想保留软件包但不要守护程序：执行 `sudo systemctl mask openstentor-guard@.service`，然后拔掉调音台再重新插上。调音台连着的时候，不要停止这个服务：如果有程序和调音台通信过，调音台会在下一次变化时卡死。

| 安装方式 | 守护程序 |
|----------|----------|
| rpm、deb、Arch | 有，对已经插着的调音台也有效 |
| NixOS 模块 | 有（`freezeProtection`） |
| 压缩包 `openstentor-<version>-linux-<arch>.tar.gz` | `sudo tar -xzf openstentor-*-linux-*.tar.gz -C /`，然后执行 `sudo /usr/libexec/openstentor/openstentor-guard-reload` |
| 源代码 | `just install`，要移除时用 `just uninstall` |
| AppImage、Flatpak | 没有：它们不能安装服务。请在旁边再装上面的压缩包，或者设置内核参数 |

### 没有 systemd 的系统

udev 不能运行一个长期存在的程序，所以要由你的服务管理器来启动守护程序。最简单的办法是用下面的内核参数。或者从压缩包里取出守护程序，把下面这个脚本作为服务运行，并让它在结束后自动重新启动，例如用 runit 时放在 `/etc/sv/openstentor-guard/run`，用 OpenRC 时设置 `supervisor=supervise-daemon` 和 `respawn_delay=2`：

```sh
#!/bin/sh
# 守护找到的第一台 RØDE 调音台。
for uevent in /sys/class/hidraw/hidraw*/device/uevent; do
    grep -qs '^HID_ID=0003:000019F7:' "$uevent" || continue
    node=${uevent#/sys/class/hidraw/}
    exec /usr/libexec/openstentor/openstentor-guard "/dev/${node%%/*}"
done
sleep 2
```

OpenStentor 对待这种守护程序和对待另一种一样。目前还没有人在这些系统上试过。

### 内核参数

内核自己也能读取调音台。这需要一个启动参数，并且要重启。对于 Pro II：

```
usbhid.quirks=0x19f7:0x0094:0x00000400,0x19f7:0x0037:0x00000400,0x19f7:0x0092:0x00000400,0x19f7:0x0078:0x00000400
```

对于 Duo：

```
usbhid.quirks=0x19f7:0x0095:0x00000400,0x19f7:0x0050:0x00000400,0x19f7:0x0093:0x00000400,0x19f7:0x0079:0x00000400
```

如果同一台电脑上两种都有，它们共用这些名额，每台各占两种 USB 模式：

```
usbhid.quirks=0x19f7:0x0094:0x00000400,0x19f7:0x0095:0x00000400,0x19f7:0x0037:0x00000400,0x19f7:0x0050:0x00000400
```

设置这个参数会替换原有的全部内容：在同时有两台的电脑上，绝不要用只针对一种型号的那一行。守护程序则涵盖每台调音台的每一种模式。

内核**总共只接受四项**，所有设备加在一起。多出来的它会忽略；而在 `usbhid` 是模块的系统（Debian、Ubuntu）上，列表更长会导致驱动无法启动：USB 键盘和鼠标都会失灵，不管有没有守护程序。本页早先的版本给出过七到十四项：如果你照抄了，请在重启之前运行下面的辅助程序。OpenStentor 会对这样的列表发出警告。第二个 `usbhid.quirks` 会覆盖第一个：只保留一个。

这四个 ID 是该型号的常规 USB 模式。不接受命令的第二个 USB 接口，以及固件更新的模式，都没有列入。

**没有任何软件包会修改启动参数。** 由你来改，改的时候调音台要插着，并使用一个会先展示计划的辅助程序：

```
sudo /usr/libexec/openstentor/openstentor-protect            # 显示计划，不做任何修改
sudo /usr/libexec/openstentor/openstentor-protect apply      # 显示计划，询问，然后应用
sudo /usr/libexec/openstentor/openstentor-protect undo       # 只移除我们自己的项
```

它会保留你其他设备的项，并把剩下的名额分给调音台，当前的 USB ID 排在最前。Pro II 和 Duo 共用这些名额，其中一台没插着时也一样。如果已经有四项其他设备的条目，调音台就没有名额了，它会这样告诉你：请改用守护程序。

它能识别 rpm-ostree、grubby、GRUB（`/etc/default/grub`）和 systemd-boot（`/etc/kernel/cmdline`），已经应用过就什么也不做，绝不删除文件（被修改的文件会留下 `.openstentor.bak` 副本），并且在动手之前会先询问（`--yes` 跳过询问，`--method` 强制指定检测方式，调音台没插着时用 `--console
pro-ii` or `--console duo`）。
之后要重启：内核只在启动时读取这个参数，在那之前不会有任何东西应用它。`openstentor info` 会报告保护是否生效，如果下次重启会让保护失效，也会发出警告。这个脚本也在源代码目录里（`packaging/linux/openstentor-protect`），供 AppImage、Flatpak 和手动安装使用。

参数和守护程序可以同时使用。如果你有守护程序，可以用 `undo` 把参数去掉。

## Nix

```
nix run github:BaptGosse/OpenStentor          # 试用
nix develop github:BaptGosse/OpenStentor      # 开发环境
```

在 NixOS 上，把这个 flake 加为输入，并启用模块。它会安装软件包、udev 规则和防卡死守护程序（用 `freezeProtection = false` 关掉守护程序）。`kernelParameter = true` 会添加内核参数：默认针对 Pro II，针对 Duo 用 `console = "duo"`，两种都有则用 `console = "both"`；其他设备的项要放在 `otherQuirks` 里，不要另写第二个 `usbhid.quirks`：

```nix
{
  imports = [ openstentor.nixosModules.default ];
  programs.openstentor.enable = true;
}
```

## Flatpak

清单文件是 `packaging/linux/flatpak/io.github.baptgosse.OpenStentor.yml`。目前只能在本地构建（crate 清单是生成的，没有提交到仓库）：

```
git clone https://github.com/flatpak/flatpak-builder-tools
packaging/linux/flatpak/generate-sources.sh flatpak-builder-tools/cargo/flatpak-cargo-generator.py
cd packaging/linux/flatpak
flatpak-builder --user --install --force-clean build-dir io.github.baptgosse.OpenStentor.yml
```

沙盒授予的权限：`--device=all`（访问 `/dev/hidraw*` 的唯一办法，同时它会暴露所有设备）、Wayland/X11、GPU、PipeWire 套接字、UDisks2 系统总线和 `/run/media`。

不能用的部分：沙盒不能安装 udev 规则，也不能安装防卡死守护程序（两样都要在主机上装，见上文；装好守护程序之后，要重新启动 Flatpak），而且运行时里没有 `pw-dump`、`pw-record`、`pw-play`、`udisksctl`、`ffmpeg`、`zenity` 和 `kdialog`，所以音频采集和播放、导入录音，以及依赖这些工具的对话框都用不了。有条件的话，请优先选原生软件包或 AppImage。

## 从源代码构建

需要 Rust 1.92 或更高版本，以及 fontconfig 和 xkbcommon 的开发文件：

```
cargo build --release --locked -p openstentor -p openstentor-device
packaging/linux/stage.sh target/release/openstentor "$PWD/stage" /usr   # 可选，摆放好各个文件
```

发布版的配置使用 fat LTO、单个代码生成单元并去除符号：链接需要几分钟到半小时，并占用约 7 GB 的空闲内存。日常快速构建请用 `cargo build -p openstentor`。

## 卸载

使用你的包管理器（`dnf remove openstentor`、`apt remove openstentor`、`pacman -R openstentor`，FreeBSD 上用 `pkg delete openstentor`）。其他 BSD 的压缩包没有卸载程序：删除 `tar -tzf` 列出的文件。插着的调音台所对应的守护程序会一直运行，直到你把调音台拔掉，免得调音台卡死。如果你设置过内核参数，请在卸载软件包之前运行 `openstentor-protect undo`，或者在卸载之后从源代码目录里运行。偏好设置和 Show 仍留在 `~/.config/openstentor` 和 `~/.local/share/openstentor` 里；想删除的话，请手动删除。
