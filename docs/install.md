# Installing OpenStentor

**This is a beta (0.7.0).** The packages are out, but little of the application has been confirmed on a real console, and the Windows, macOS and BSD files have only been opened on test machines, without a console. Do not use it for the first time during a live show, and save your setup first. The shortest way is the rpm, deb or Arch repository described below: OpenStentor is then updated with the system. Every file is also on the [releases page](https://github.com/BaptGosse/OpenStentor/releases).

[Windows](#windows), [macOS](#macos), [FreeBSD](#freebsd), [OpenBSD, NetBSD and DragonFly](#openbsd-netbsd-and-dragonfly), or Linux below. What works on each system is in
[platforms.md](platforms.md).

## File names

Each release has one file per system and processor. The names never change form, so that a download
button can be computed from the system and the processor:

| System | Processor | Preferred file | Other files |
|--------|-----------|----------------|-------------|
| Windows 10, 11 | x86-64 | `openstentor-<version>-windows-x86_64.msi` | `openstentor-<version>-windows-setup.exe`, any processor; `openstentor-<version>-windows-x86_64-portable.exe` and `openstentor-<version>-windows-x86_64.zip`, nothing to install |
| Windows 11 | ARM64 | `openstentor-<version>-windows-aarch64.msi` | the same `-windows-setup.exe`; `-windows-aarch64-portable.exe` and `-windows-aarch64.zip` |
| Windows 10 | 32-bit x86 | `openstentor-<version>-windows-i686.msi` | the same `-windows-setup.exe`; `-windows-i686-portable.exe` and `-windows-i686.zip` |
| Windows 10, 11 | all three | `openstentor-<version>-windows.msixbundle`, only once it is signed | `openstentor-<version>-windows.appinstaller` beside it |
| macOS 12 and later | Apple silicon and Intel | `openstentor-<version>-macos-universal.dmg` | |
| Linux, glibc 2.35 and later | x86-64 | `OpenStentor-<version>-x86_64.AppImage` | `openstentor_<version>_amd64.deb`, `openstentor-<version>-1.fc44.x86_64.rpm`, `openstentor-<version>-1.el10.x86_64.rpm`, `openstentor-<version>-1.suse.x86_64.rpm`, `openstentor-<version>-linux-x86_64.tar.gz`, `openstentor-<version>-1-x86_64.pkg.tar.zst`, `OpenStentor-<version>-x86_64.flatpak`, `openstentor_<version>_amd64.snap`, `openstentor-<version>_1.x86_64.xbps`, `openstentor-<version>_1.x86_64-musl.xbps`, `openstentor-<version>-x86_64-1_bg.txz` |
| Linux, glibc 2.35 and later | ARM64 | `OpenStentor-<version>-aarch64.AppImage` | `openstentor_<version>_arm64.deb`, `openstentor-<version>-1.fc44.aarch64.rpm`, `openstentor-<version>-1.el10.aarch64.rpm`, `openstentor-<version>-1.suse.aarch64.rpm`, `openstentor-<version>-linux-aarch64.tar.gz`, `openstentor-<version>-1-aarch64.pkg.tar.zst`, `OpenStentor-<version>-aarch64.flatpak`, `openstentor_<version>_arm64.snap`, `openstentor-<version>_1.aarch64.xbps`, `openstentor-<version>_1.aarch64-musl.xbps` |
| Linux, glibc 2.35 and later | ARMv7 with hardware floating point | `openstentor_<version>_armhf.deb` | `openstentor-<version>-linux-armv7.tar.gz` |
| Linux, glibc 2.35 and later | RISC-V 64 | `openstentor_<version>_riscv64.deb` | `openstentor-<version>-linux-riscv64.tar.gz` |
| Linux, glibc 2.35 and later | 32-bit x86 | `openstentor_<version>_i386.deb` | `openstentor-<version>-linux-i686.tar.gz` |
| Linux, musl (Alpine 3.24 and later) | x86-64 | `openstentor-<version>-linux-musl-x86_64.tar.gz` | `openstentor-<version>-r0.x86_64.apk`, `openstentor-openrc-<version>-r0.x86_64.apk` |
| Linux, musl (Alpine 3.24 and later) | ARM64 | `openstentor-<version>-linux-musl-aarch64.tar.gz` | `openstentor-<version>-r0.aarch64.apk`, `openstentor-openrc-<version>-r0.aarch64.apk` |
| FreeBSD 14 | x86-64 | `openstentor-<version>-freebsd14-amd64.pkg` | |
| FreeBSD 14 | ARM64 | `openstentor-<version>-freebsd14-aarch64.pkg` | |
| FreeBSD 15 | x86-64 | `openstentor-<version>-freebsd15-amd64.pkg` | |
| OpenBSD, NetBSD, DragonFly | x86-64 | `openstentor-<version>-openbsd-x86_64.tar.gz` | `-netbsd-` and `-dragonfly-` in place of `-openbsd-` |

`<version>` has no leading `v`. The archives of Linux hold a `usr` folder to unpack at the root:
`sudo tar -xzf openstentor-<version>-linux-<processor>.tar.gz -C /`.

## Windows

Windows 10 and 11 are the only Windows versions OpenStentor is built for: Rust has needed Windows 10 since 1.78, and the
program has never been tried on anything older.

Three ways to install it, with the same look and the same result:

- **The `.msi`** (preferred): open it and follow the wizard. It asks for the folder, whether to add a shortcut in the
  Start menu and on the desktop and the `openstentor` command in new terminals, and offers to open OpenStentor at the
  end. It speaks the language of Windows: English, French, German, Spanish, Italian, Dutch, Russian, Chinese
  (simplified) and Danish. An older version, the 0.1.0 included, is replaced and Installed apps keeps one entry.
- **The `-windows-setup.exe`**: one file for the three processors. It picks the right MSI, shows the same pages in the
  same languages, and installs it. Removing it is done in Installed apps, like the MSI, which it leaves as the only entry.
  It is about three times heavier, because it carries all three.

Two more need no installation, for a USB stick or a computer where you may not install:

- **The portable program**, `openstentor-<version>-windows-<processor>-portable.exe`: one file, to take when you want
  nothing else. Open it where it is. It keeps its settings, shows, recordings and cache in an `OpenStentor-data` folder
  beside itself, and writes nothing in `%APPDATA%`, `%LOCALAPPDATA%` or the registry. What you delete goes to the
  `Trash` folder in it, which you empty yourself. When it cannot write there (a read-only drive, Program Files) it says
  so and uses the usual folders. If another copy of OpenStentor is already running, that one answers and the portable
  program says so: quit the other one first. It cannot start with Windows, and its notifications come under the name of
  Windows PowerShell.
- **The `.zip`**: unpack it anywhere and open `OpenStentor.exe`; it also holds the command line program,
  `bin\openstentor.exe`. It uses `%APPDATA%\openstentor` like the MSI, unless a folder named `OpenStentor-data` stands
  beside `OpenStentor.exe`: create one to make it portable too, and the command line program follows it.

Silent installs, for scripts and for a fleet of computers:

```
msiexec /i openstentor-<version>-windows-x86_64.msi /qn
msiexec /i openstentor-<version>-windows-x86_64.msi /qn DESKTOPSHORTCUT=1 STARTMENUSHORTCUT=0 ADDTOPATH=0 INSTALLFOLDER="D:\OpenStentor"
openstentor-<version>-windows-setup.exe /VERYSILENT /SUPPRESSMSGBOXES /TASKS="desktop,startmenu,path" /DIR="D:\OpenStentor"
msiexec /x openstentor-<version>-windows-x86_64.msi /qn
```

Removing OpenStentor never deletes your shows, your sounds and your settings: they stay in `%APPDATA%\openstentor`, and the
wizard says so before it removes anything.

The files are not signed yet, the portable program included: Windows shows "Windows protected your PC"; choose "More info", then "Run anyway".

**MSIX.** The `.msixbundle` is the format of the Microsoft Store and of the "Install" button of Windows 11. It is not
offered to anybody until it is signed, because Windows refuses a package that is unsigned or signed by a stranger.
Once there is a certificate (secrets `MSIX_CERTIFICATE` and `MSIX_CERTIFICATE_PASSWORD`, variables `MSIX_IDENTITY_NAME`
and `MSIX_PUBLISHER`), the bundle is signed and comes with an `.appinstaller` that the site serves; a double click on it
installs the bundle and keeps it up to date. In the Store, Microsoft signs it. What changes against the MSI:

| | MSI, setup, zip | MSIX |
|-|-----------------|------|
| Where the program lives | `C:\Program Files\OpenStentor` | `C:\Program Files\WindowsApps`, read-only |
| Shows, sounds, library | `%APPDATA%\openstentor` | `Documents\openstentor`, so that removing the package keeps them |
| Settings and caches | `%APPDATA%`, `%LOCALAPPDATA%` | the same folders, but private to the package and removed with it |
| Start at login | `Run` key of the registry | the startup task of the package (Settings, Apps, Startup) |
| `openstentor` command | `PATH` | an execution alias, no `PATH` change |

The first time the MSIX runs, it copies the shows and the library of `%APPDATA%\openstentor` into `Documents\openstentor`,
and leaves the originals where they were. Both formats can be installed side by side; keep one.

Converting sounds needs ffmpeg: `winget install Gyan.FFmpeg`.

## macOS

Open the `.dmg` and drag OpenStentor to Applications. The application is not notarised yet: the first
time, macOS refuses to open it; go to System Settings, Privacy and Security, and choose "Open
Anyway".

The level meters listen to the console's USB audio, so macOS asks for access to the microphone.
Nothing is recorded or sent; refuse and everything but the meters works. Converting sounds needs
ffmpeg: `brew install ffmpeg`.

## FreeBSD

Take the `.pkg` of your release, 14 or 15: a package only installs on the release it was made for.

```
sudo pkg add ./openstentor-<version>-freebsd14-amd64.pkg
sudo pkg install libxkbcommon dejavu ffmpeg pipewire
```

It creates the group `openstentor`. To reach a console, load the driver, join the group and let the rule give
it the console. A console that is plugged in gets the group by itself; the script is for the ones that were there
when the machine started:

```
sudo kldload hidraw
sudo sysrc -f /boot/loader.conf hidraw_load=YES
sudo pw groupmod openstentor -m "$USER"
sudo sysrc openstentor_hidraw_enable=YES
sudo service devd restart
sudo service openstentor_hidraw start
```

Log in again so that the group counts. If OpenStentor says that it is not allowed to open the console, the same
steps are on its page. The window needs a font, an X11 or Wayland session and `libxkbcommon`; converting sounds
needs ffmpeg and previews need `pw-play`. The pad storage is used when you mount it, for example
`sudo mount -t msdosfs /dev/da0s1 /mnt`, or when your desktop does; OpenStentor never mounts or formats a disk.
This was tried in a virtual machine, without a console: [platforms.md](platforms.md#freebsd).

## OpenBSD, NetBSD and DragonFly

Unpack the archive at the root, which puts the files in `/usr/local`:
`sudo tar -xzf openstentor-<version>-openbsd-x86_64.tar.gz -C /`. The window needs a font, libxkbcommon and an
X11 session. These systems open the interface with the simulated console only (`openstentor --demo`): they have
no access to the console, and [platforms.md](platforms.md#openbsd-netbsd-and-dragonfly) says why. Tried in a
virtual machine, without a console.

## Linux

Goal: from download to a connected console in two minutes. Two steps:

1. install the package (short path below);
2. plug the console in and start OpenStentor.

The AppImage and the Flatpak need a third one, see [Freeze protection](#freeze-protection).

Packages are on the [releases page](https://github.com/BaptGosse/OpenStentor/releases). Fedora, Debian, Ubuntu and Arch
also have a [repository](#repositories): add it once, and the system then updates OpenStentor with everything else.
Every file is listed in `SHA256SUMS` and carries a build provenance attestation:

```
sha256sum -c SHA256SUMS --ignore-missing
gh attestation verify <file> --repo BaptGosse/OpenStentor
```

## Repositories

Two commands per system, then `dnf upgrade`, `apt upgrade` or `pacman -Syu` keep OpenStentor up to date. The
repositories are signed. The key of the project has this fingerprint, to compare before you trust it:

```
81F9713FF802032E525D7450016A27829811841F
```

The repository is shared by the programs of BaptGosse: [BaptGosse/linux-packages](https://github.com/BaptGosse/linux-packages). The package of this one
is named `openstentor`. The repository files are small: the address and the key are in a package, `baptgosse-release`, that
the commands below install with the application, so a later change of address or key reaches you with a normal
update. For how this is built and published, see [repositories.md](repositories.md).

**If you added the repository of OpenStentor for the 0.2.0**, there is nothing to do: your next normal update moves the
computer to this one. `dnf` asks once more to accept the key, which is the same, because it keeps one answer per address.
On Debian and Arch, the package that carries the address keeps its name, `openstentor-release`, and so does the section
`[openstentor]` of `pacman.conf`.

### Fedora, Nobara, Bazzite and other rpm systems (x86-64, ARM64)

```
sudo dnf config-manager addrepo --from-repofile=https://packages.baptgosse.eu/rpm/baptgosse.repo
sudo dnf install baptgosse-release openstentor
```

`dnf` shows the key and its fingerprint the first time and asks to import it: compare it with the one above.
On dnf 4 (Fedora 40 and older) the first command is
`sudo dnf config-manager --add-repo https://packages.baptgosse.eu/rpm/baptgosse.repo`.
On Silverblue, Kinoite and Bazzite:
`sudo curl -fsSLo /etc/yum.repos.d/baptgosse.repo https://packages.baptgosse.eu/rpm/baptgosse.repo && rpm-ostree install baptgosse-release openstentor`,
then restart.

Check the key without installing anything:
`curl -fsSL https://packages.baptgosse.eu/rpm/baptgosse.asc | gpg --show-keys --fingerprint`.

Remove: `sudo dnf remove openstentor baptgosse-release`. The key stays in the rpm database; to remove it too, find it
with `rpm -qa gpg-pubkey --qf '%{NAME}-%{VERSION}-%{RELEASE} %{SUMMARY}\n'` and give its name to `sudo rpm -e`.

### Debian, Ubuntu, Mint, Pop!_OS (amd64, arm64, armhf, riscv64, i386)

```
sudo curl -fsSL --create-dirs -o /etc/apt/keyrings/baptgosse.gpg https://packages.baptgosse.eu/deb/baptgosse.gpg -o /etc/apt/sources.list.d/baptgosse.sources https://packages.baptgosse.eu/deb/baptgosse.sources
sudo apt update && sudo apt install baptgosse-release openstentor
```

The key is used for this repository only (`Signed-By` in the `.sources` file), never `apt-key`. `curl` is
`sudo apt install curl` if it is missing. Check the key: `gpg --show-keys --fingerprint /etc/apt/keyrings/baptgosse.gpg`.

Remove: `sudo apt purge openstentor baptgosse-release`. If `baptgosse-release` was never installed, also
`sudo rm /etc/apt/sources.list.d/baptgosse.sources /etc/apt/keyrings/baptgosse.gpg`.

### Arch, Manjaro, EndeavourOS (x86-64, ARM64)

```
curl -fsSL https://packages.baptgosse.eu/arch/baptgosse.asc | sudo pacman-key --add - && sudo pacman-key --lsign-key 81F9713FF802032E525D7450016A27829811841F && sudo pacman -U https://packages.baptgosse.eu/arch/baptgosse-release.pkg.tar.zst
printf '\n[baptgosse]\nInclude = /etc/pacman.d/baptgosse-mirrorlist\n' | sudo tee -a /etc/pacman.conf >/dev/null && sudo pacman -Syu openstentor
```

The first command trusts only the key whose fingerprint you give: it fails if the downloaded key is another one.
`pacman.conf` cannot be changed by a package, so it only points to `/etc/pacman.d/baptgosse-mirrorlist`, a file
that `baptgosse-release` owns and updates.

Remove: `sudo pacman -Rns openstentor baptgosse-release`, delete the two `[baptgosse]` lines of
`/etc/pacman.conf`, then `sudo pacman-key --delete 81F9713FF802032E525D7450016A27829811841F`.

### openSUSE Leap 16.0, Tumbleweed (x86-64, ARM64)

```
sudo zypper addrepo https://packages.baptgosse.eu/rpm-suse/baptgosse.repo
sudo zypper install baptgosse-release openstentor
```

`zypper` shows the key and its fingerprint the first time and asks whether to trust it: compare it with the one above.
Check the key without installing anything: `curl -fsSL https://packages.baptgosse.eu/rpm-suse/baptgosse.asc | gpg --show-keys --fingerprint`.

Remove: `sudo zypper remove openstentor baptgosse-release`.

### AlmaLinux, Rocky Linux, CentOS Stream, RHEL 10 (x86-64, ARM64)

```
sudo dnf config-manager --add-repo https://packages.baptgosse.eu/rpm-el10/baptgosse.repo
sudo dnf install baptgosse-release openstentor
```

If `dnf` does not know `config-manager`, first run `sudo dnf install dnf-plugins-core`. `dnf` then asks to import the key:
compare its fingerprint with the one above. ffmpeg, which converts the sounds, comes from EPEL: `sudo dnf install epel-release`
before the second command. Check the key without installing anything: `curl -fsSL https://packages.baptgosse.eu/rpm-el10/baptgosse.asc | gpg --show-keys --fingerprint`.

Remove: `sudo dnf remove openstentor baptgosse-release`.

### Other distributions

AppImage, archives, Nix and Flatpak: see the next sections.

## Your distribution

One package serves a whole family: Ubuntu, Zorin OS and Pop!_OS take the same deb, AlmaLinux and Rocky Linux the same rpm. The [download page](https://openstentor.baptgosse.eu/downloads/) finds your distribution by its name and gives the file and the command of its family; this table is the same list. "Based on" is the oldest base the file installs on: the deb needs glibc 2.35 (Debian 12, Ubuntu 22.04), the Fedora rpm is built on Fedora 44, the RHEL one on RHEL 10, the openSUSE one on Leap 16.0. An older base cannot install the file, and the AppImage needs the same glibc: use the Flatpak, with its limits, or build from source.

<!-- distributions -->
| Distribution | Package | Install the file | Based on |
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

On Bazzite, Silverblue, Kinoite, Bluefin and Aurora the command layers the package with `rpm-ostree`: restart to use it. On openSUSE MicroOS, Aeon and Kalpa the file goes into the next snapshot, and the system must restart. On SteamOS the system folders are read-only and an update of SteamOS erases what was put there: use the AppImage from your home folder. The udev rule and the freeze guard need the system, and were not tried there.

Tried in a container, without a console: openSUSE Leap and Tumbleweed (zypper), AlmaLinux, Rocky Linux and CentOS Stream (dnf), Alpine (apk), NixOS (a virtual machine) and the Flatpak (its own sandbox). Each trial installs the file, runs `openstentor --version`, opens every page with the simulated console without a graphics card, updates from the previous release when it has the same kind of file, and removes it. Not tried: RHEL itself, postmarketOS, openSUSE MicroOS, SteamOS, and the systems that use the package of another.

### openSUSE (Tumbleweed, Leap, MicroOS)

The rpm `openstentor-<version>-1.suse.<processor>.rpm` is built on Leap 16.0 and installs on Tumbleweed too. `sudo zypper install --allow-unsigned-rpm ./<file>` installs it with what it needs: `pipewire-tools`, `udisks2`, `xdg-utils`, a file dialog (`zenity` or `kdialog`) and an `ffmpeg` (the `ffmpeg-7` of the system repositories, or the one of Packman). The option is needed because the package is not signed yet. Update by installing the next file the same way: the guard is not restarted. Remove: `sudo zypper remove openstentor`. On MicroOS: `sudo transactional-update pkg install --allow-unsigned-rpm ./<file>`, then restart (not tried).

### RHEL 10, AlmaLinux, Rocky Linux, CentOS Stream

The rpm `openstentor-<version>-1.el10.<processor>.rpm` is built on AlmaLinux 10, against the libraries of RHEL 10. RHEL does not ship ffmpeg, which converts the sounds: it comes from EPEL (`sudo dnf install epel-release`, then `sudo dnf install ffmpeg-free`) or from RPM Fusion, so the package only recommends it, and everything but the conversion of sounds and recordings works without it. Install: `sudo dnf install ./<file>`; remove: `sudo dnf remove openstentor`. RHEL 9 and older (glibc 2.34) cannot run the file: use the Flatpak or build from source. RHEL itself was not tried: it needs a subscription, and the file is built from the same sources and libraries as the one of AlmaLinux.

### Alpine and postmarketOS

Two apk packages per processor, made from the musl archive without compiling again: `openstentor` and `openstentor-openrc`, the service of the freeze guard, installed with OpenRC. Until the signed repository exists: `sudo apk add --allow-untrusted ./openstentor-<version>-r0.x86_64.apk ./openstentor-openrc-<version>-r0.x86_64.apk`. They bring `ffmpeg`, `pipewire-tools`, `udisks2`, `xdg-utils` and `zenity`. Start the guard with `sudo rc-update add openstentor-guard default && sudo rc-service openstentor-guard start`: one guard runs for each console that is plugged in, and stopping the service leaves them running until the console is unplugged. The udev rule gives the user at the screen access to the console with udev (eudev) and elogind; with mdev alone only root can open it. Remove: `sudo apk del openstentor-openrc openstentor`. postmarketOS takes the same packages; it was not tried, the trial runs in Alpine.

### Void, Gentoo, Slackware, Snap

**Void Linux.** `openstentor-<version>_1.<processor>.xbps` (`x86_64` or `aarch64`, and `-musl` for the musl flavour), made from the archive of the same libc: `xbps-rindex -a ./openstentor-<version>_1.x86_64.xbps && sudo xbps-install --repository=. openstentor`. It brings `ffmpeg`, `pipewire`, `udisks2`, `xdg-utils` and `zenity`, and a runit service for the guard: `sudo ln -s /etc/sv/openstentor-guard /var/service/`. `packaging/linux/void/srcpkgs/openstentor/template` is the template for void-packages, not built yet. The xbps packages were tried in a container, without a console.

**Gentoo.** The overlay is the folder `packaging/gentoo`: `media-sound/openstentor` builds from source with the vendored crates (Rust 1.92), `media-sound/openstentor-bin` takes the archive of the release. Put the folder where Portage reads an overlay, make the `Manifest` with `pkgdev manifest` once the release exists, then `sudo emerge media-sound/openstentor-bin`. With OpenRC, start the guard with `rc-update add openstentor-guard default`. Not tried: it needs the Portage tree.

**Slackware.** `openstentor-<version>-x86_64-1_bg.txz`, made by `packaging/slackware/openstentor.SlackBuild` from the glibc archive. It is for Slackware -current: the program needs glibc 2.35 and Slackware 15.0 has 2.33. `sudo upgradepkg --install-new ./<file>`, then start `/etc/rc.d/rc.openstentor-guard` from `rc.local`. Only the installation, the upgrade and the removal were tried, in a base image without a desktop, and the program was not run there.

**Snap.** `snap/snapcraft.yaml` builds `openstentor_<version>_<arch>.snap`: `sudo snap install --dangerous ./<file>`, then connect by hand `sudo snap connect openstentor:raw-usb`, or the console stays out of reach. The guard and the console storage do not work in a snap. Publishing in the Snap Store needs an account and is left to the maintainer.

**GNU Guix and Solus** have no package: both build from source in their own repository, with their own Rust, and the AppImage, the Flatpak and the archive already run there.

## Short path per distribution

The table installs one file you downloaded; it does not update itself. Prefer the repositories above when your system has one.

| Distribution | Command |
|--------------|---------|
| Fedora, Nobara, Bazzite (RPM) | `sudo dnf install ./openstentor-<version>-1.fc44.x86_64.rpm` |
| Fedora Silverblue, Kinoite, Bazzite | `rpm-ostree install ./openstentor-<version>-1.fc44.x86_64.rpm`, then restart |
| openSUSE Tumbleweed, Leap | `sudo zypper install --allow-unsigned-rpm ./openstentor-<version>-1.suse.x86_64.rpm` |
| AlmaLinux, Rocky Linux, RHEL, CentOS Stream 10 | `sudo dnf install ./openstentor-<version>-1.el10.x86_64.rpm` |
| Debian, Ubuntu, Mint, Pop!_OS | `sudo apt install ./openstentor_<version>_amd64.deb` (`arm64` on ARM) |
| Arch, Manjaro, EndeavourOS | `sudo pacman -U ./openstentor-<version>-1-x86_64.pkg.tar.zst` (`aarch64` on ARM) |
| NixOS | see [Nix](#nix) |
| Any other distribution | AppImage: `chmod +x OpenStentor-<version>-x86_64.AppImage && ./OpenStentor-<version>-x86_64.AppImage` |
| Alpine, postmarketOS | `sudo apk add --allow-untrusted ./openstentor-<version>-r0.x86_64.apk ./openstentor-openrc-<version>-r0.x86_64.apk` |
| Immutable or sandbox-only | Flatpak, with limits: see [Flatpak](#flatpak) |

The RPM and the deb pull their runtime tools in by themselves. The AppImage, Flatpak and Nix
(outside NixOS) need the tools listed below on the host.

The application speaks nine languages. The Chinese one needs a font with the Han characters on the system: most
desktops already have one, and the packages only suggest it. Without such a font, the Chinese characters may show as
empty squares: install one, for example Noto Sans CJK.

## From a version with the former name

The application was called OpenCaster before its first public version. <!-- FORMER name -->

1. Install OpenStentor. Its rpm, deb and Arch packages remove a package of the former name by themselves; on
   Windows the new `.msi` replaces the old one. On macOS, put the old application in the trash.
2. If the old version was installed by hand, run `packaging/linux/remove-former.sh` from the source tree, once
   with `sudo` for the files of the whole system and once without for those of your home folder. It shows the
   list and asks. Both can be installed meanwhile: two guards that read the same console do no harm.
3. Unplug the console and plug it in again, when you do not need it: the old guard ends there. Do not stop it
   while the console is plugged in.

At its first start OpenStentor copies the shows, settings and state of the old version, and leaves the originals
where they are. It opens shows, boards and voice presets saved by it. A kernel parameter set by the old helper
keeps working: `openstentor-protect` recognises it. Two things are not taken over: "Start at login", to switch on
again in Settings, and the microphone sources made on the Computer page, which go on working but are no longer
listed (files `60-*.conf` of `~/.config/pipewire/pipewire.conf.d`, to delete by hand).

## Runtime tools

OpenStentor calls these programs; the native packages depend on them.

| Tool | Package (Fedora / Debian / Arch) | Used for |
|------|----------------------------------|----------|
| `ffmpeg` | ffmpeg-free or ffmpeg / ffmpeg / ffmpeg | converting recordings and pad sounds |
| `pw-dump`, `pw-record`, `pw-play` | pipewire-utils / pipewire-bin / pipewire | console audio devices and meters |
| `udisksctl` | udisks2 / udisks2 / udisks2 | mounting the console storage |
| `zenity` or `kdialog` | zenity or kdialog | file dialogs |
| `xdg-open` | xdg-utils | opening links and folders |

## Access to the console (udev)

The packages install `70-openstentor.rules`, which tags the console's `hidraw` node `uaccess` so
the logged-in user can open it without being root. The package applies it at once, also to a console
that is already plugged in. For the AppImage and the Flatpak, install it once by hand:

```
sudo install -Dm644 70-openstentor.rules /etc/udev/rules.d/70-openstentor.rules
sudo udevadm control --reload-rules
```

(the file is in `packaging/linux/` of the source, and under `share/openstentor/udev/` in the Flatpak).

## Freeze protection

Once a program has talked to the console, the console reports every change to the computer and waits
until the report is read. If nothing reads its control interface any more, it waits forever: faders and
buttons stop answering until it is restarted. Something must keep reading.

### The guard

The packages install it, and there is nothing to set up: no command, no restart, no boot parameter.

1. `openstentor-guard` is a small program that does one thing: it reads the control interface of one
   console and throws everything away. It never writes to it.
2. A udev rule starts it as a service as soon as a RØDE console is plugged in, whatever its model and USB
   mode: `openstentor-guard@hidraw12.service`, one per console.
3. Linux gives each program its own copy of what the console sends, so the guard takes nothing from
   OpenStentor. It sleeps between two reports, without a timer.
4. It runs without any of the powers of root: no network, one device, read-only.
5. Before it opens a console, OpenStentor checks that a guard is listening to that very console, or that the
   kernel is (see below). Otherwise it does not open it, and says what to do.
6. The guard ends when the console is unplugged, and never before: an update does not restart it, and
   removing the package does not stop it.

What it rests on, moment by moment: [docs/architecture/freeze-guard.md](architecture/freeze-guard.md).

To check it:

```
openstentor info                                  # Protection:  active (the guard is listening to the console)
systemctl list-units 'openstentor-guard@*'        # one line per console, active (running)
```

To remove it, remove the package, then unplug the console once. To keep the package without the guard:
`sudo systemctl mask openstentor-guard@.service`, then unplug the console and plug it in again. Do not stop
the service while the console is plugged in: if a program has talked to the console, it freezes at the
next change.

| Installed from | Guard |
|----------------|-------|
| rpm, deb, Arch | yes, also for a console that is already plugged in |
| NixOS module | yes (`freezeProtection`) |
| archive `openstentor-<version>-linux-<arch>.tar.gz` | `sudo tar -xzf openstentor-*-linux-*.tar.gz -C /`, then `sudo /usr/libexec/openstentor/openstentor-guard-reload` |
| source | `just install`, then `just uninstall` to remove it |
| apk (Alpine, postmarketOS) | with OpenRC: `rc-update add openstentor-guard default` (see above) |
| AppImage, Flatpak | no: they cannot install a service. Install the archive above beside them, or set the kernel parameter |

### Without systemd

udev cannot run a program that lasts, so your service manager has to start the guard. The simplest is the
kernel parameter below. Or take the guard from the archive and run this script as a service that is
started again when it ends, for example as `/etc/sv/openstentor-guard/run` with runit, or with
`supervisor=supervise-daemon` and `respawn_delay=2` with OpenRC:

```sh
#!/bin/sh
# Guards the first RØDE console found.
for uevent in /sys/class/hidraw/hidraw*/device/uevent; do
    grep -qs '^HID_ID=0003:000019F7:' "$uevent" || continue
    node=${uevent#/sys/class/hidraw/}
    exec /usr/libexec/openstentor/openstentor-guard "/dev/${node%%/*}"
done
sleep 2
```

OpenStentor recognises that guard like the other one. Nobody has tried it on these systems yet.

### Kernel parameter

The kernel can read the console by itself. It takes a boot parameter and a restart. For a Pro II:

```
usbhid.quirks=0x19f7:0x0094:0x00000400,0x19f7:0x0037:0x00000400,0x19f7:0x0092:0x00000400,0x19f7:0x0078:0x00000400
```

for a Duo:

```
usbhid.quirks=0x19f7:0x0095:0x00000400,0x19f7:0x0050:0x00000400,0x19f7:0x0093:0x00000400,0x19f7:0x0079:0x00000400
```

and for both on one computer, which share the places, two USB modes each:

```
usbhid.quirks=0x19f7:0x0094:0x00000400,0x19f7:0x0095:0x00000400,0x19f7:0x0037:0x00000400,0x19f7:0x0050:0x00000400
```

Setting the parameter replaces all of it: never use the line of one model on a computer that has both. The
guard covers every mode of every console.

The kernel takes **four entries in all**, every device together. It ignores the rest, and where `usbhid` is
a module (Debian, Ubuntu) a longer list keeps the driver from starting: USB keyboards and mice stop
working, with or without the guard. Earlier versions of this page gave seven to fourteen entries: if you
copied them, run the helper below before you restart. OpenStentor warns about such a list. A second `usbhid.quirks` is written over the first: keep one.

The four ids are the normal USB modes of the model. The second USB port, which takes no command, and the
mode of a firmware update are left out.

**No package changes boot parameters.** You do it, with the console plugged in and a helper that shows its
plan first:

```
sudo /usr/libexec/openstentor/openstentor-protect            # show the plan, change nothing
sudo /usr/libexec/openstentor/openstentor-protect apply      # show the plan, ask, apply
sudo /usr/libexec/openstentor/openstentor-protect undo       # remove only our entries
```

It keeps the entries of your other devices and gives the console the places left, its current USB id
first. A Pro II and a Duo share them, also when one of them is unplugged. With four other entries there is no place for the console, and it says so: use the guard.

It detects rpm-ostree, grubby, GRUB (`/etc/default/grub`) and systemd-boot (`/etc/kernel/cmdline`),
does nothing when already applied, never deletes a file (edited files get a `.openstentor.bak` copy),
and asks before acting (`--yes` to skip the question, `--method` to force a detection,
`--console pro-ii` or `--console duo` when the console is not plugged in). Restart afterwards: the kernel reads the
parameter only while it starts, and nothing applies it before. `openstentor info` reports whether the
protection is active, and warns when the next restart would lose it. The script is also in the source
tree (`packaging/linux/openstentor-protect`), for the AppImage, Flatpak and manual installs.

Parameter and guard can be used together. If you have the guard, you can take the parameter away with
`undo`.

## Nix

```
nix run github:BaptGosse/OpenStentor          # try it
nix develop github:BaptGosse/OpenStentor      # development shell
```

On NixOS, add the flake as an input and enable the module. It installs the package, the udev rules and
the freeze guard (turn that off with `freezeProtection = false`). `kernelParameter = true` adds the kernel
parameter, for a Pro II, for a Duo with `console = "duo"` or for both with `console = "both"`; entries of other devices then go in
`otherQuirks`, not in a second `usbhid.quirks`:

```nix
{
  imports = [ openstentor.nixosModules.default ];
  programs.openstentor.enable = true;
}
```

The flake is locked: `flake.lock` fixes the version of nixpkgs. The Builds workflow builds it on x86-64 and ARM64, runs it, opens every page, installs and removes it from a profile, and starts a NixOS virtual machine with the module switched on, where the program, the udev rule and the unit of the guard are looked for.

## Flatpak

The bundle `OpenStentor-<version>-<processor>.flatpak` is in each release: `flatpak install --user ./OpenStentor-<version>-x86_64.flatpak` (the runtime comes from Flathub). It is built offline from `Cargo.lock` with the manifest `packaging/linux/flatpak/io.github.baptgosse.OpenStentor.yml`. Submitting it to Flathub is left to the maintainer: `packaging/linux/flatpak/flathub-manifest.sh` makes the manifest, with the source archive of the release, and the list of crates to give them.

What the sandbox is given, and nothing else: `--device=all` (the only way to reach `/dev/hidraw*`, and it exposes every device), the window (Wayland or X11, and the graphics card), the PipeWire socket, read-only views of `/run/openstentor-guard` and `/sys/module/usbhid`, and the notification and tray services. It has no access to your files, to the USB disks or to the system bus: `flatpak override --user --filesystem=<folder>` gives it a folder.

What does not work inside: the sandbox can install neither the udev rule nor the freeze guard (do both on the host, see above, then start the Flatpak again), and the runtime has no `pw-dump`, `pw-record`, `pw-play`, `udisksctl`, `ffmpeg`, `zenity` or `kdialog`. The console audio devices, recording and playing, the transfers from the SD card and the pad storage, the conversion of sounds and the file dialogs are unavailable. Prefer a native package or the AppImage when you can. The bundle was tried in a Flatpak sandbox, without a console.

## Building from source

Rust 1.92 or later, plus the fontconfig and xkbcommon development files:

```
cargo build --release --locked -p openstentor -p openstentor-device
packaging/linux/stage.sh target/release/openstentor "$PWD/stage" /usr   # optional, lays out the files
```

The release profile uses fat LTO, one codegen unit, and stripped symbols: the link
takes from a few minutes to half an hour and needs about 7 GB of free memory. For quick local builds use
`cargo build -p openstentor`.

## Updating

A package from one of our repositories updates with the system. With Nix, update the flake (`nix flake update`), then rebuild. A file you installed by hand (rpm, deb, Flatpak, AppImage, archive, Windows or macOS installer) does not: install the next version over it. Your shows and settings stay.

OpenStentor can tell you that a new version is out. In Settings, About, **Look for a new version** asks once and says the result in one sentence: you have the latest version, a version is out, or why it could not look. **Look once a day** is off until you turn it on. A look is one ordinary request to `openstentor.baptgosse.eu`, for a file of a few bytes that names the latest release (`https://openstentor.baptgosse.eu/version.json`). It carries the name `OpenStentor` and nothing else: no version, no system, no identifier. Nothing is downloaded or installed.

With the switch on, the application looks once a day at most, a minute or more after it starts, never while a recording runs, and says something only when there is a new version: one quiet line, once for each version, which "Not now" hides. If OpenStentor came from one of our repositories (dnf, zypper, apt or pacman), the line says that the package manager will bring the new version; otherwise, Nix included, it opens the download page. Without a window, `openstentor check-update` (or `openstentor --check-update`) prints the result and exits with 0 whether or not there is something new, and with an error only when it could not look. The Flatpak has no access to the network, so it cannot look: the latest version is on the download page.

## Uninstalling

Use your package manager (`dnf remove openstentor`, `apt remove openstentor`, `pacman -R openstentor`, `zypper remove openstentor`, `apk del openstentor-openrc openstentor`, `pkg delete openstentor` on FreeBSD). The archives of the other BSDs have no remover: delete the files that
`tar -tzf` lists.
The guard of a console that is plugged in goes on until you unplug it, so that the console does not
freeze. If you had set the kernel parameter, run `openstentor-protect undo` before removing the package, or
from the source tree afterwards. Preferences and shows stay in `~/.config/openstentor` and
`~/.local/share/openstentor`; remove them by hand if you want to.
