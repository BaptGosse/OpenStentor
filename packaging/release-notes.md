**OpenStentor 0.4.0 is a beta.** Muting, listening, the virtual faders, the pads, sending sounds to pads, recording a
sound onto a pad, and cutting and exporting recordings were tried by hand with a RØDECaster Pro II on firmware 1.7.7, on
Linux x86-64. Nothing that is new in this version has been tried on a real console yet. The files for the other Linux
distributions and for the BSDs were tried in containers or virtual machines, and the Windows and macOS files on test
machines, all without a console. The Windows and macOS files are not signed. Do not use it for the first time during a
live show, and save your setup first (Shows page, "Save the console as it is now").

OpenStentor is a free, open-source application for the RØDECaster Pro II. It shows the console live and lets you control
it from your computer, with a simple mode and an advanced mode, a command line and a local control socket. It is an
independent project, not made by RØDE. Details: [README](https://github.com/BaptGosse/OpenStentor#readme),
[what works today](https://github.com/BaptGosse/OpenStentor#what-works-today).

## What is new

The main additions:

- A soundboard on your computer. The Pads page has a second side, "On this computer": tiles that each play a sound
  from your library, through the usual output or through a channel of the console so that it reaches the stream. A
  click, a MIDI trigger pad of the console, a keyboard shortcut or the command line (`openstentor sound play NAME`)
  plays a tile. Nothing is written to the console.
- Channels arranged by dragging. The key at the top of the Channels page opens the faders of the console: drag a
  source onto the fader you want. Nothing is written while you arrange, and before it applies anything the page asks
  when a source would be heard at once.
- A setup guide. The first time a console answers, a guide in six steps opens by itself, and you can skip any step:
  language and theme, the console and its firmware, the microphones, the headphones, the arrangement of the faders,
  and what was set.
- Windows without installing. `openstentor-<version>-windows-<processor>-portable.exe` is one file for a USB stick or
  a computer where you may not install. It keeps its settings in an `OpenStentor-data` folder beside itself.

Also new:

- Packages for openSUSE, RHEL 10 and the systems built on it, Alpine, postmarketOS, Void, Slackware, Gentoo, Flatpak and
  Snap, and for FreeBSD, OpenBSD, NetBSD and DragonFly. Only FreeBSD can reach a console: the other three open the
  interface with the simulated console. The download page finds your distribution by its name.
- Choosing a source in the list of a channel, linking a stereo pair and "Put it on a fader" on the Mixes page now ask
  first when the source would be heard at once, as the arrangement does.
- The repository for rpm, deb and Arch has a new address, shared with other programs (see below).

The full list is in [CHANGELOG.md](https://github.com/BaptGosse/OpenStentor/blob/main/CHANGELOG.md).

## Which file

Use a repository if there is one for your system: it updates OpenStentor with the rest. The commands are in the
[installation guide](https://github.com/BaptGosse/OpenStentor/blob/main/docs/install.md). The repositories have a new
address, [packages.baptgosse.eu](https://packages.baptgosse.eu), shared with other programs. If you added the
repository for the 0.2.0, your next update moves the computer there by itself; `dnf` asks once more to accept the key,
which is the same (`81F9713FF802032E525D7450016A27829811841F`). Not yet: Flathub, AUR, Homebrew, winget.

| System | Repository | File of this release |
|--------|------------|----------------------|
| Fedora, Nobara, Bazzite | rpm repository | `openstentor-0.4.0-1.fc44.x86_64.rpm` (or `aarch64`), then `sudo dnf install ./<file>` |
| Debian, Ubuntu, Mint, Pop!_OS | deb repository | `openstentor_0.4.0_amd64.deb` (`arm64`, `armhf`, `riscv64`, `i386`), then `sudo apt install ./<file>` |
| Arch, Manjaro, EndeavourOS | Arch repository | `openstentor-0.4.0-1-x86_64.pkg.tar.zst` (`aarch64`), then `sudo pacman -U ./<file>` |
| openSUSE Leap 16.0, Tumbleweed | none yet | `openstentor-0.4.0-1.suse.x86_64.rpm` (`aarch64`), then `sudo zypper install --allow-unsigned-rpm ./<file>`; tried in a container, without a console |
| RHEL 10, AlmaLinux, Rocky Linux, CentOS Stream | none yet | `openstentor-0.4.0-1.el10.x86_64.rpm` (`aarch64`), then `sudo dnf install ./<file>`; ffmpeg comes from EPEL; tried in a container, without a console |
| Any other Linux | none | `OpenStentor-0.4.0-x86_64.AppImage` (or `aarch64`): it cannot install the freeze guard, see the guide |
| Alpine, postmarketOS | none yet | `openstentor-0.4.0-r0.x86_64.apk` and `openstentor-openrc-0.4.0-r0.x86_64.apk` (`aarch64`), then `sudo apk add --allow-untrusted ./<files>`; or `openstentor-0.4.0-linux-musl-<processor>.tar.gz`; tried in a container, without a console |
| Void Linux | none yet | `openstentor-0.4.0_1.x86_64.xbps` (`aarch64`, `-musl`), see the guide; tried in a container, without a console |
| Slackware -current, Gentoo, Snap | none | `openstentor-0.4.0-x86_64-1_bg.txz`, the overlay `packaging/gentoo`, `openstentor_0.4.0_amd64.snap`: see the guide |
| NixOS, Nix | the flake | `nix run github:BaptGosse/OpenStentor`, and a module for NixOS in the guide |
| Flatpak, any distribution | none | `OpenStentor-0.4.0-x86_64.flatpak` (`aarch64`), with limits: see the guide |
| Windows 10, 11 | none | `openstentor-0.4.0-windows-setup.exe` for any processor, or the smaller `openstentor-0.4.0-windows-x86_64.msi` (`aarch64`, `i686`) |
| Windows 10, 11, without installing | none | for a USB stick or a computer where you may not install: `openstentor-0.4.0-windows-x86_64-portable.exe` (`aarch64`, `i686`), one file that keeps its settings in an `OpenStentor-data` folder beside itself, or `openstentor-0.4.0-windows-x86_64.zip`, which also holds the command line program (`bin\openstentor.exe`) |
| macOS 12 and later | none | `openstentor-0.4.0-macos-universal.dmg` |
| FreeBSD 14, 15 | none | `openstentor-0.4.0-freebsd14-amd64.pkg` (`freebsd14-aarch64`, `freebsd15-amd64`), then `sudo pkg add ./<file>`; tried in a virtual machine, without a console |
| OpenBSD, NetBSD, DragonFly | none | `openstentor-0.4.0-openbsd-x86_64.tar.gz` (`-netbsd-`, `-dragonfly-`), unpacked at the root with `sudo tar -xzf <file> -C /`; the interface opens with the simulated console only; tried in a virtual machine |

Check the files: `sha256sum -c SHA256SUMS --ignore-missing`. Each one also carries a build provenance
attestation: `gh attestation verify <file> --repo BaptGosse/OpenStentor`.

Windows shows "Windows protected your PC": choose "More info", then "Run anyway". macOS refuses the first opening:
System Settings, Privacy and Security, "Open Anyway". Both are expected: the files are not signed, the portable program included.

## Uninstalling

The application writes its settings, shows and state in your own folders only (on Linux `~/.config/openstentor`,
`~/.local/share/openstentor` and `~/.local/state/openstentor`, on Windows `%APPDATA%\openstentor`, or `OpenStentor-data` beside the portable program) and changes the
console only when you ask it to. To uninstall, use the package manager or the Windows settings; the folders stay
until you delete them. The freeze guard of a plugged console keeps running until you unplug it. More: the
[installation guide](https://github.com/BaptGosse/OpenStentor/blob/main/docs/install.md#uninstalling).

## Reporting

[Open an issue](https://github.com/BaptGosse/OpenStentor/issues/new/choose) and choose "Bug report": the form asks
for your system, the console and its firmware, and the diagnostics report (Settings, Diagnostics, "Copy
diagnostics"), which holds no personal data. Never attach a show or a backup: they can hold passwords. Security
problems are reported in private: see SECURITY.md.

## En français

**OpenStentor 0.4.0 est une bêta.** Couper le son, écouter, les faders virtuels, les pads, envoyer des sons sur les
pads, enregistrer un son sur un pad, et couper et exporter des enregistrements ont été essayés à la main avec une
RØDECaster Pro II en firmware 1.7.7, sous Linux x86-64. Rien de ce qui est nouveau dans cette version n'a encore été
essayé sur une vraie console. Les fichiers des autres distributions Linux et des BSD ont été essayés dans des
conteneurs ou des machines virtuelles, et ceux de Windows et macOS sur des machines d'essai, tous sans console. Les
fichiers Windows et macOS ne sont pas signés (Windows et macOS les refusent d'abord : « Informations complémentaires »
puis « Exécuter quand même », ou Réglages Système, Confidentialité et sécurité, « Ouvrir quand même »). Ne l'utilisez
pas pour la première fois pendant une émission en direct, et sauvegardez d'abord vos réglages (page Shows, enregistrer
la console dans un fichier).

OpenStentor est une application libre et gratuite pour la RØDECaster Pro II. C'est un projet indépendant de RØDE.

Les principales nouveautés :

- une table de sons sur votre ordinateur : la page Pads a un second côté, « Sur cet ordinateur », avec des touches qui
  jouent chacune un son de votre bibliothèque, sur la sortie habituelle ou sur une voie de la console pour que le son
  arrive dans le stream. Un clic, un pad déclencheur MIDI de la console, un raccourci clavier ou la ligne de commande
  (`openstentor sound play NOM`) joue une touche. Rien n'est écrit sur la console ;
- des voies organisées en les faisant glisser : la touche en haut de la page Voies ouvre les faders de la console, et
  vous faites glisser une source sur le fader voulu. Rien n'est écrit pendant que vous organisez, et avant d'appliquer
  quoi que ce soit la page demande confirmation quand une source serait entendue aussitôt ;
- un guide de configuration : la première fois qu'une console répond, un guide en six étapes s'ouvre tout seul, et
  vous pouvez passer chaque étape : langue et thème, la console et son micrologiciel, les microphones, les casques,
  l'agencement des faders, et ce qui a été réglé ;
- Windows sans installation : `openstentor-<version>-windows-<processeur>-portable.exe` est un seul fichier pour une clé
  USB ou un ordinateur où vous ne pouvez pas installer. Il garde ses réglages dans un dossier `OpenStentor-data` à côté
  de lui.

Et aussi : des paquets pour openSUSE, RHEL 10 et ses dérivées, Alpine, postmarketOS, Void, Slackware, Gentoo, Flatpak et
Snap, et pour FreeBSD, OpenBSD, NetBSD et DragonFly (seul FreeBSD peut joindre une console, les trois autres ouvrent
l'interface avec la console simulée) ; la page de téléchargement trouve votre distribution par son nom ; choisir une
source dans la liste d'une voie, lier une paire stéréo et « La placer sur un fader » demandent maintenant confirmation
quand la source serait entendue aussitôt ; et le dépôt rpm, deb et Arch a une nouvelle adresse, partagée avec d'autres
programmes.

Prenez le fichier de votre système dans le tableau ci-dessus, en commençant par les dépôts, qui mettent OpenStentor à
jour avec le système ; vérifiez-le avec `sha256sum -c SHA256SUMS --ignore-missing`. Les dépôts rpm, deb et Arch sont
décrits dans le guide d'installation. Pour désinstaller, passez par le gestionnaire de paquets ; les
réglages et les shows restent dans `~/.config/openstentor` et `~/.local/share/openstentor` (`%APPDATA%\openstentor`
sous Windows, ou `OpenStentor-data` à côté du programme portable) jusqu'à ce que vous les supprimiez. Pour signaler un
problème, ouvrez un ticket « Bug report » avec le rapport de diagnostic (Réglages, Diagnostic).
