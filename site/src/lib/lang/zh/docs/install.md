# 安装 OpenStentor

**这是测试版（0.8.0）。** 安装包已经发布，但只有很少的功能在真实的调音台上得到确认，Windows、macOS 和 BSD 的文件只在测试机器上打开过，没有连接调音台。请不要第一次就在直播中使用，并先备份你的设置。最简单的方式是使用下面介绍的 rpm、deb 或 Arch 软件源：OpenStentor 会随系统一起更新。所有文件也都在[版本页面](https://github.com/BaptGosse/OpenStentor/releases)。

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
| Linux，glibc 2.35 及更高版本 | x86-64 | `OpenStentor-<version>-x86_64.AppImage` | `openstentor_<version>_amd64.deb`、`openstentor-<version>-1.fc44.x86_64.rpm`, `openstentor-<version>-1.el10.x86_64.rpm`, `openstentor-<version>-1.suse.x86_64.rpm`、`openstentor-<version>-linux-x86_64.tar.gz`、`openstentor-<version>-1-x86_64.pkg.tar.zst`, `OpenStentor-<version>-x86_64.flatpak`, `openstentor_<version>_amd64.snap`, `openstentor-<version>_1.x86_64.xbps`, `openstentor-<version>_1.x86_64-musl.xbps`, `openstentor-<version>-x86_64-1_bg.txz` |
| Linux，glibc 2.35 及更高版本 | ARM64 | `OpenStentor-<version>-aarch64.AppImage` | `openstentor_<version>_arm64.deb`、`openstentor-<version>-1.fc44.aarch64.rpm`, `openstentor-<version>-1.el10.aarch64.rpm`, `openstentor-<version>-1.suse.aarch64.rpm`、`openstentor-<version>-linux-aarch64.tar.gz`、`openstentor-<version>-1-aarch64.pkg.tar.zst`, `OpenStentor-<version>-aarch64.flatpak`, `openstentor_<version>_arm64.snap`, `openstentor-<version>_1.aarch64.xbps`, `openstentor-<version>_1.aarch64-musl.xbps` |
| Linux，glibc 2.35 及更高版本 | ARMv7，带硬件浮点 | `openstentor_<version>_armhf.deb` | `openstentor-<version>-linux-armv7.tar.gz` |
| Linux，glibc 2.35 及更高版本 | RISC-V 64 | `openstentor_<version>_riscv64.deb` | `openstentor-<version>-linux-riscv64.tar.gz` |
| Linux，glibc 2.35 及更高版本 | 32 位 x86 | `openstentor_<version>_i386.deb` | `openstentor-<version>-linux-i686.tar.gz` |
| Linux，musl（Alpine 3.24 及更高版本） | x86-64 | `openstentor-<version>-linux-musl-x86_64.tar.gz` | `openstentor-<version>-r0.x86_64.apk`, `openstentor-openrc-<version>-r0.x86_64.apk` |
| Linux，musl（Alpine 3.24 及更高版本） | ARM64 | `openstentor-<version>-linux-musl-aarch64.tar.gz` | `openstentor-<version>-r0.aarch64.apk`, `openstentor-openrc-<version>-r0.aarch64.apk` |
| FreeBSD 14 | x86-64 | `openstentor-<version>-freebsd14-amd64.pkg` | |
| FreeBSD 14 | ARM64 | `openstentor-<version>-freebsd14-aarch64.pkg` | |
| FreeBSD 15 | x86-64 | `openstentor-<version>-freebsd15-amd64.pkg` | |
| OpenBSD, NetBSD, DragonFly | x86-64 | `openstentor-<version>-openbsd-x86_64.tar.gz` | 用 `-netbsd-` 和 `-dragonfly-` 代替 `-openbsd-` |

`<version>` 前面没有 `v`。Linux 的压缩包里有一个 `usr` 文件夹，要解压到根目录：`sudo tar -xzf openstentor-<version>-linux-<processor>.tar.gz -C /`。

## Windows

OpenStentor 只为 Windows 10 和 11 构建：Rust 从 1.78 起要求 Windows 10，而且这个程序从未在更旧的系统上试过。

有三种安装方式，外观和结果都一样：

- **`.msi`**（推荐）：打开它，按向导操作。向导会询问安装文件夹，询问是否在开始菜单和桌面上添加快捷方式、是否让 `openstentor` 命令在新终端中可用，最后还会提示打开 OpenStentor。向导使用 Windows 的语言：英语、法语、德语、西班牙语、意大利语、荷兰语、俄语、简体中文和丹麦语。旧版本（包括 0.1.0）会被替换，“已安装的应用”里只保留一个条目。
- **`-windows-setup.exe`**：一个文件适用于三种处理器。它会选出合适的 MSI，以同样的语言显示同样的页面，并完成安装。卸载同样在“已安装的应用”里进行，和 MSI 一样，那里只留下 MSI 这一个条目。它的体积约为 MSI 的三倍，因为三个 MSI 都在里面。

另有两种无需安装，适合 U 盘或不能安装软件的电脑：

- **便携版程序**，`openstentor-<version>-windows-<processor>-portable.exe`：只有一个文件，不想要别的时选它。在它所在的位置直接打开。它把设置、Show、录音和缓存保存在自己旁边的 `OpenStentor-data` 文件夹里，不会向 `%APPDATA%`、`%LOCALAPPDATA%` 或注册表写入任何内容。你删除的内容会进入其中的 `Trash` 文件夹，由你自己清空。如果无法写入那里（只读磁盘、Program Files），它会说明，并改用通常的文件夹。如果已经有另一个 OpenStentor 副本在运行，作出应答的是那个副本，便携版程序会告诉你：请先退出另一个。它不能随 Windows 启动，它的通知会显示为 Windows PowerShell，而且因为没有签名，Windows 会像对其他文件一样拦截它（见下文）。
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

这个软件源由 BaptGosse 的各个程序共用：[BaptGosse/linux-packages](https://github.com/BaptGosse/linux-packages)。本程序的包叫 `openstentor`。软件源的配置文件很小：地址和密钥放在 `baptgosse-release` 包里，下面的命令会把它和应用一起装上，所以以后地址或密钥有变动，会通过一次普通更新送到你手上。构建和发布的方式见 [repositories.md](repositories.md)。

**如果你为 0.2.0 添加过 OpenStentor 的软件源**，什么都不用做：下一次普通更新就会把电脑转到这个软件源。`dnf` 会再问一次是否接受密钥，密钥还是同一把，因为它按地址分别记住答案。在 Debian 和 Arch 上，存放地址的包仍叫 `openstentor-release`，`pacman.conf` 里的 `[openstentor]` 一节也保持原名。

### Fedora、Nobara、Bazzite 和其他 rpm 系统（x86-64、ARM64）

```
sudo dnf config-manager addrepo --from-repofile=https://packages.baptgosse.eu/rpm/baptgosse.repo
sudo dnf install baptgosse-release openstentor
```

第一次运行时，`dnf` 会显示密钥及其指纹，并询问是否导入：请和上面的指纹核对。在 dnf 4（Fedora 40 及更早版本）上，第一条命令是 `sudo dnf config-manager --add-repo https://packages.baptgosse.eu/rpm/baptgosse.repo`。在 Silverblue、Kinoite 和 Bazzite 上：`sudo curl -fsSLo /etc/yum.repos.d/baptgosse.repo https://packages.baptgosse.eu/rpm/baptgosse.repo && rpm-ostree install baptgosse-release openstentor`，然后重启。

不安装任何东西，也可以检查密钥：`curl -fsSL https://packages.baptgosse.eu/rpm/baptgosse.asc | gpg --show-keys --fingerprint`。

卸载：`sudo dnf remove openstentor baptgosse-release`。密钥仍留在 rpm 数据库里；要把它也删掉，先用 `rpm -qa gpg-pubkey --qf '%{NAME}-%{VERSION}-%{RELEASE} %{SUMMARY}\n'` 找到它，再把它的名字交给 `sudo rpm -e`。

### Debian、Ubuntu、Mint、Pop!_OS（amd64、arm64、armhf、riscv64、i386）

```
sudo curl -fsSL --create-dirs -o /etc/apt/keyrings/baptgosse.gpg https://packages.baptgosse.eu/deb/baptgosse.gpg -o /etc/apt/sources.list.d/baptgosse.sources https://packages.baptgosse.eu/deb/baptgosse.sources
sudo apt update && sudo apt install baptgosse-release openstentor
```

这把密钥只用于这个软件源（在 `.sources` 文件里用 `Signed-By` 指定），绝不使用 `apt-key`。如果没有 `curl`，用 `sudo apt install curl` 安装。检查密钥：`gpg --show-keys --fingerprint /etc/apt/keyrings/baptgosse.gpg`。

卸载：`sudo apt purge openstentor baptgosse-release`。如果从来没有安装过 `baptgosse-release`，还要执行 `sudo rm /etc/apt/sources.list.d/baptgosse.sources /etc/apt/keyrings/baptgosse.gpg`。

### Arch、Manjaro、EndeavourOS（x86-64、ARM64）

```
curl -fsSL https://packages.baptgosse.eu/arch/baptgosse.asc | sudo pacman-key --add - && sudo pacman-key --lsign-key 81F9713FF802032E525D7450016A27829811841F && sudo pacman -U https://packages.baptgosse.eu/arch/baptgosse-release.pkg.tar.zst
printf '\n[baptgosse]\nInclude = /etc/pacman.d/baptgosse-mirrorlist\n' | sudo tee -a /etc/pacman.conf >/dev/null && sudo pacman -Syu openstentor
```

第一条命令只信任你给出指纹的那把密钥：如果下载到的是另一把，命令会失败。软件包不能修改 `pacman.conf`，所以这里只让它指向 `/etc/pacman.d/baptgosse-mirrorlist`，这个文件归 `baptgosse-release` 所有，也由它更新。

卸载：`sudo pacman -Rns openstentor baptgosse-release`，删掉 `/etc/pacman.conf` 里 `[baptgosse]` 的那两行，然后执行 `sudo pacman-key --delete 81F9713FF802032E525D7450016A27829811841F`。

### openSUSE Leap 16.0、Tumbleweed（x86-64、ARM64）

```
sudo zypper addrepo https://packages.baptgosse.eu/rpm-suse/baptgosse.repo
sudo zypper install baptgosse-release openstentor
```

第一次运行时，`zypper` 会显示密钥及其指纹，并询问是否信任：请和上面的指纹核对。不安装任何东西也能检查密钥：`curl -fsSL https://packages.baptgosse.eu/rpm-suse/baptgosse.asc | gpg --show-keys --fingerprint`。

卸载：`sudo zypper remove openstentor baptgosse-release`。

### AlmaLinux、Rocky Linux、CentOS Stream、RHEL 10（x86-64、ARM64）

```
sudo dnf config-manager --add-repo https://packages.baptgosse.eu/rpm-el10/baptgosse.repo
sudo dnf install baptgosse-release openstentor
```

如果 `dnf` 不认识 `config-manager`，请先运行 `sudo dnf install dnf-plugins-core`。随后 `dnf` 会询问是否导入密钥：请和上面的指纹核对。用来转换声音的 ffmpeg 来自 EPEL：在第二条命令之前运行 `sudo dnf install epel-release`。不安装任何东西也能检查密钥：`curl -fsSL https://packages.baptgosse.eu/rpm-el10/baptgosse.asc | gpg --show-keys --fingerprint`。

卸载：`sudo dnf remove openstentor baptgosse-release`。

### 其他发行版

AppImage、压缩包、Nix 和 Flatpak：见后面几节。

## 你的发行版

一个软件包服务一整个家族：Ubuntu、Zorin OS 和 Pop!_OS 用同一个 deb，AlmaLinux 和 Rocky Linux 用同一个 rpm。[下载页面](https://openstentor.baptgosse.eu/downloads/)会按名称找到你的发行版，并给出它所属家族的文件和命令；下表是同一份清单。“基于”是文件能安装的最旧基础：deb 需要 glibc 2.35（Debian 12、Ubuntu 22.04），Fedora 的 rpm 在 Fedora 44 上构建，RHEL 的在 RHEL 10 上构建，openSUSE 的在 Leap 16.0 上构建。更旧的基础无法安装该文件，AppImage 也需要同样的 glibc：请使用有局限的 Flatpak，或从源代码构建。

<!-- distributions -->
| 发行版 | 软件包 | 安装文件 | 基于 |
|--------------|---------|------------------|----------|
| Debian | Debian | `sudo apt install ./<file>` | Debian 12+ |
| Ubuntu | Debian | `sudo apt install ./<file>` | Ubuntu 22.04+ |
| Linux Mint | Debian | `sudo apt install ./<file>` | Linux Mint 21+ |
| Zorin OS | Debian | `sudo apt install ./<file>` | Zorin OS 17+ |
| Pop!_OS | Debian | `sudo apt install ./<file>` | Ubuntu 22.04+ |
| elementary OS | Debian | `sudo apt install ./<file>` | elementary OS 7+ |
| KDE neon | Debian | `sudo apt install ./<file>` |  |
| MX Linux | Debian | `sudo apt install ./<file>` | MX Linux 23+ |
| Kali Linux | Debian | `sudo apt install ./<file>` |  |
| Raspberry Pi OS | Debian | `sudo apt install ./<file>` | Raspberry Pi OS 12 (Bookworm)+ |
| Deepin | Debian | `sudo apt install ./<file>` | Deepin 23+ |
| Fedora | Fedora | `sudo dnf install ./<file>` | Fedora 44+ |
| Nobara | Fedora | `sudo dnf install ./<file>` | Fedora 44+ |
| Ultramarine | Fedora | `sudo dnf install ./<file>` | Fedora 44+ |
| Bazzite | Fedora | `rpm-ostree install ./<file>` | Fedora 44+ |
| Fedora Silverblue | Fedora | `rpm-ostree install ./<file>` | Fedora 44+ |
| Fedora Kinoite | Fedora | `rpm-ostree install ./<file>` | Fedora 44+ |
| Bluefin | Fedora | `rpm-ostree install ./<file>` | Fedora 44+ |
| Aurora | Fedora | `rpm-ostree install ./<file>` | Fedora 44+ |
| AlmaLinux | RHEL | `sudo dnf install ./<file>` | RHEL 10+ |
| Rocky Linux | RHEL | `sudo dnf install ./<file>` | RHEL 10+ |
| RHEL | RHEL | `sudo dnf install ./<file>` | RHEL 10+ |
| CentOS Stream | RHEL | `sudo dnf install ./<file>` | RHEL 10+ |
| openSUSE Tumbleweed | openSUSE | `sudo zypper install --allow-unsigned-rpm ./<file>` |  |
| openSUSE Leap | openSUSE | `sudo zypper install --allow-unsigned-rpm ./<file>` | openSUSE Leap 16.0+ |
| openSUSE MicroOS | openSUSE | `sudo transactional-update pkg install --allow-unsigned-rpm ./<file>` |  |
| Arch Linux | Arch | `sudo pacman -U ./<file>` |  |
| Manjaro | Arch | `sudo pacman -U ./<file>` |  |
| EndeavourOS | Arch | `sudo pacman -U ./<file>` |  |
| CachyOS | Arch | `sudo pacman -U ./<file>` |  |
| Garuda Linux | Arch | `sudo pacman -U ./<file>` |  |
| SteamOS | AppImage | `chmod +x ./<file>.AppImage && ./<file>.AppImage` |  |
| Alpine Linux | Alpine | `sudo apk add --allow-untrusted ./<file>` | Alpine 3.24+ |
| postmarketOS | Alpine | `sudo apk add --allow-untrusted ./<file>` | Alpine 3.24+ |
| NixOS | Nix | `nix run github:BaptGosse/OpenStentor` |  |
| Void Linux | Void | `xbps-rindex -a ./<file>.xbps && sudo xbps-install --repository=. openstentor` |  |
| Gentoo | AppImage, overlay | `chmod +x ./<file>.AppImage && ./<file>.AppImage` |  |
| Slackware | Slackware | `sudo upgradepkg --install-new ./<file>` | Slackware -current+ |
<!-- /distributions -->

在 Bazzite、Silverblue、Kinoite、Bluefin 和 Aurora 上，该命令用 `rpm-ostree` 叠加软件包：重启后才能使用。在 openSUSE MicroOS、Aeon 和 Kalpa 上，文件进入下一个快照，系统必须重启。在 SteamOS 上，系统文件夹是只读的，SteamOS 的更新会抹掉放在那里的东西：请从主目录运行 AppImage。udev 规则和防冻结守护程序需要系统文件夹，在那里没有试过。

已在容器中试过，没有调音台：openSUSE Leap 和 Tumbleweed（zypper）、AlmaLinux、Rocky Linux 和 CentOS Stream（dnf）、Alpine（apk）、NixOS（虚拟机）以及 Flatpak（它自己的沙盒）。每次试验都会安装文件、运行 `openstentor --version`、在没有显卡的情况下用模拟调音台打开每个页面、在上一版本有同类文件时从上一版本更新，然后将其卸载。没有试过：RHEL 本身、postmarketOS、openSUSE MicroOS、SteamOS，以及使用其他系统软件包的系统。

### openSUSE（Tumbleweed、Leap、MicroOS）

rpm `openstentor-<version>-1.suse.<processor>.rpm` 在 Leap 16.0 上构建，也可以安装在 Tumbleweed 上。`sudo zypper install --allow-unsigned-rpm ./<file>` 会连同所需组件一起安装：`pipewire-tools`、`udisks2`、`xdg-utils`、文件对话框（`zenity` 或 `kdialog`）以及 `ffmpeg`（系统软件源中的 `ffmpeg-7`，或 Packman 的）。需要这个选项，是因为软件包还没有签名。更新时用同样的方式安装下一个文件：守护程序不会重新启动。卸载：`sudo zypper remove openstentor`。在 MicroOS 上：`sudo transactional-update pkg install --allow-unsigned-rpm ./<file>`，然后重启（没有试过）。

### RHEL 10、AlmaLinux、Rocky Linux、CentOS Stream

rpm `openstentor-<version>-1.el10.<processor>.rpm` 在 AlmaLinux 10 上构建，使用 RHEL 10 的库。RHEL 不带用于转换声音的 ffmpeg：它来自 EPEL（`sudo dnf install epel-release`，然后 `sudo dnf install ffmpeg-free`）或 RPM Fusion，所以软件包只是推荐它，没有它时，除声音和录音的转换外一切正常。安装：`sudo dnf install ./<file>`；卸载：`sudo dnf remove openstentor`。RHEL 9 及更早版本（glibc 2.34）无法运行该文件：请使用 Flatpak 或从源代码构建。RHEL 本身没有试过：它需要订阅，而且这个文件与 AlmaLinux 的文件用的是相同的源代码和库。

### Alpine 和 postmarketOS

每种处理器有两个 apk 包，由 musl 压缩包制作，不重新编译：`openstentor` 和 `openstentor-openrc`（防冻结守护程序的服务，随 OpenRC 一起安装）。在签名的软件仓库出现之前：`sudo apk add --allow-untrusted ./openstentor-<version>-r0.x86_64.apk ./openstentor-openrc-<version>-r0.x86_64.apk`。它们会带上 `ffmpeg`、`pipewire-tools`、`udisks2`、`xdg-utils` 和 `zenity`。用 `sudo rc-update add openstentor-guard default && sudo rc-service openstentor-guard start` 启动守护程序：每台插着的调音台都有一个守护程序，停止服务后它们仍会运行，直到调音台被拔掉。udev 规则借助 udev（eudev）和 elogind 让坐在屏幕前的用户访问调音台；只有 mdev 时，只有 root 能打开它。卸载：`sudo apk del openstentor-openrc openstentor`。postmarketOS 使用同样的软件包；没有试过，试验在 Alpine 中运行。

### Void, Gentoo, Slackware, Snap

**Void Linux。** `openstentor-<version>_1.<processor>.xbps`（`x86_64` 或 `aarch64`，musl 版本带 `-musl`），由相同 libc 的压缩包制作：`xbps-rindex -a ./openstentor-<version>_1.x86_64.xbps && sudo xbps-install --repository=. openstentor`。它会带上 `ffmpeg`、`pipewire`、`udisks2`、`xdg-utils` 和 `zenity`，以及守护程序的 runit 服务：`sudo ln -s /etc/sv/openstentor-guard /var/service/`。`packaging/linux/void/srcpkgs/openstentor/template` 是给 void-packages 的模板，还没有构建过。xbps 软件包已在容器中试过，没有调音台。

**Gentoo。** overlay 就是文件夹 `packaging/gentoo`：`media-sound/openstentor` 用自带的 crate 从源代码构建（Rust 1.92），`media-sound/openstentor-bin` 使用该版本的压缩包。把文件夹放到 Portage 读取 overlay 的位置，版本发布后用 `pkgdev manifest` 生成 `Manifest`，然后执行 `sudo emerge media-sound/openstentor-bin`。使用 OpenRC 时，用 `rc-update add openstentor-guard default` 启动守护程序。没有试过：需要 Portage 树。

**Slackware。** `openstentor-<version>-x86_64-1_bg.txz`，由 `packaging/slackware/openstentor.SlackBuild` 用 glibc 压缩包制作。它面向 Slackware -current：程序需要 glibc 2.35，而 Slackware 15.0 只有 2.33。执行 `sudo upgradepkg --install-new ./<file>`，然后在 `rc.local` 中启动 `/etc/rc.d/rc.openstentor-guard`。只在没有桌面的基础镜像中试过安装、升级和删除，程序没有在那里运行。

**Snap。** `snap/snapcraft.yaml` 构建 `openstentor_<version>_<arch>.snap`：`sudo snap install --dangerous ./<file>`，然后手动连接 `sudo snap connect openstentor:raw-usb`，否则够不到调音台。守护程序和调音台的存储在 snap 中无法使用。发布到 Snap Store 需要账号，由维护者负责。

**GNU Guix 和 Solus** 没有软件包：两者都在自己的仓库里用自己的 Rust 从源代码构建，而 AppImage、Flatpak 和压缩包在那里已经能运行。

## 各发行版的简短做法

下表安装的是你自己下载的一个文件，它不会自动更新。如果你的系统有软件源，优先用上面的软件源。

| 发行版 | 命令 |
|--------|------|
| Fedora、Nobara、Bazzite（RPM） | `sudo dnf install ./openstentor-<version>-1.fc44.x86_64.rpm` |
| Fedora Silverblue、Kinoite、Bazzite | `rpm-ostree install ./openstentor-<version>-1.fc44.x86_64.rpm`，然后重启 |
| openSUSE Tumbleweed、Leap | `sudo zypper install --allow-unsigned-rpm ./openstentor-<version>-1.suse.x86_64.rpm` |
| AlmaLinux、Rocky Linux、RHEL、CentOS Stream 10 | `sudo dnf install ./openstentor-<version>-1.el10.x86_64.rpm` |
| Debian、Ubuntu、Mint、Pop!_OS | `sudo apt install ./openstentor_<version>_amd64.deb`（ARM 上用 `arm64`） |
| Arch、Manjaro、EndeavourOS | `sudo pacman -U ./openstentor-<version>-1-x86_64.pkg.tar.zst`（ARM 上用 `aarch64`） |
| NixOS | 见 [Nix](#nix) |
| 其他任何发行版 | AppImage：`chmod +x OpenStentor-<version>-x86_64.AppImage && ./OpenStentor-<version>-x86_64.AppImage` |
| Alpine、postmarketOS | `sudo apk add --allow-untrusted ./openstentor-<version>-r0.x86_64.apk ./openstentor-openrc-<version>-r0.x86_64.apk` |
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
| apk（Alpine、postmarketOS） | 配合 OpenRC：`rc-update add openstentor-guard default`（见上文） |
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

flake 已锁定：`flake.lock` 固定了 nixpkgs 的版本。Builds 工作流在 x86-64 和 ARM64 上构建它、运行它、打开每个页面、通过配置文件安装并移除它，并启动一台开启了该模块的 NixOS 虚拟机，在其中查找程序、udev 规则和守护程序的单元。

## Flatpak

每个版本都带有软件包 `OpenStentor-<version>-<processor>.flatpak`：`flatpak install --user ./OpenStentor-<version>-x86_64.flatpak`（运行时来自 Flathub）。它按清单 `packaging/linux/flatpak/io.github.baptgosse.OpenStentor.yml` 依据 `Cargo.lock` 离线构建。提交到 Flathub 由维护者负责：`packaging/linux/flatpak/flathub-manifest.sh` 会生成带有该版本源代码压缩包的清单，以及需要交给他们的 crate 列表。

沙盒得到的权限，仅此而已：`--device=all`（访问 `/dev/hidraw*` 的唯一办法，它会暴露所有设备）、窗口（Wayland 或 X11 以及显卡）、PipeWire 套接字、对 `/run/openstentor-guard` 和 `/sys/module/usbhid` 的只读视图，以及通知和托盘服务。它不能访问你的文件、USB 磁盘或系统总线：`flatpak override --user --filesystem=<folder>` 可以给它一个文件夹。

在里面不能用的：沙盒既不能安装 udev 规则，也不能安装防冻结守护程序（请在宿主系统上装好两者，见上文，然后重新启动 Flatpak），而且运行时里没有 `pw-dump`、`pw-record`、`pw-play`、`udisksctl`、`ffmpeg`、`zenity` 和 `kdialog`。调音台的音频设备、录音和播放、从 SD 卡和打击垫存储传输、声音的转换以及文件对话框都不可用。有条件时请优先使用原生软件包或 AppImage。该软件包在 Flatpak 沙盒中试过，没有调音台。

## 从源代码构建

需要 Rust 1.92 或更高版本，以及 fontconfig 和 xkbcommon 的开发文件：

```
cargo build --release --locked -p openstentor -p openstentor-device
packaging/linux/stage.sh target/release/openstentor "$PWD/stage" /usr   # 可选，摆放好各个文件
```

发布版的配置使用 fat LTO、单个代码生成单元并去除符号：链接需要几分钟到半小时，并占用约 7 GB 的空闲内存。日常快速构建请用 `cargo build -p openstentor`。

## 更新

来自我们软件源的软件包会随系统一起更新。使用 Nix 时，请更新 flake（`nix flake update`）后重新构建。手动安装的文件（rpm、deb、Flatpak、AppImage、压缩包、Windows 或 macOS 安装程序）不会：把新版本直接装在旧版本上即可。你的 Show 和设置都会保留。

OpenStentor 可以告诉你有新版本发布。在“设置”的“关于”里，**检查新版本**只询问一次，并用一句话给出结果：你使用的已是最新版本，有新版本发布，或者为什么没能检查。**每天检查一次**在你打开之前一直是关闭的。一次检查就是向 `openstentor.baptgosse.eu` 发出的一个普通请求，取回一个只有几个字节、写明最新发布版本的文件（`https://openstentor.baptgosse.eu/version.json`）。请求只带名称 `OpenStentor`，别无其他：没有版本，没有系统，没有标识符。不会下载或安装任何东西。

开关打开后，应用每天最多检查一次，在启动一分钟或更久之后，录音期间绝不检查，只有出现新版本时才会提示：一行不打扰的文字，每个版本只出现一次，点“暂不”即可隐藏。如果 OpenStentor 来自我们的软件源（dnf、zypper、apt 或 pacman），这行文字会说明新版本将由包管理器提供；否则（包括 Nix）会打开下载页面。不开窗口时，`openstentor check-update`（或 `openstentor --check-update`）会打印结果，不论有没有新版本都以 0 退出，只有没能检查时才以错误退出。Flatpak 不能访问网络，因此无法检查：最新版本请看下载页面。

## 卸载

使用你的包管理器（`dnf remove openstentor`、`apt remove openstentor`、`pacman -R openstentor`、`zypper remove openstentor`、`apk del openstentor-openrc openstentor`，FreeBSD 上用 `pkg delete openstentor`）。其他 BSD 的压缩包没有卸载程序：删除 `tar -tzf` 列出的文件。插着的调音台所对应的守护程序会一直运行，直到你把调音台拔掉，免得调音台卡死。如果你设置过内核参数，请在卸载软件包之前运行 `openstentor-protect undo`，或者在卸载之后从源代码目录里运行。偏好设置和 Show 仍留在 `~/.config/openstentor` 和 `~/.local/share/openstentor` 里；想删除的话，请手动删除。
