**OpenStentor 0.7.0 is a beta.** On a RØDECaster Pro II on firmware 1.7.7, on Linux x86-64, these were tried by hand:
muting, listening, the virtual faders, the pads, sending and recording sounds on pads, cutting and exporting recordings,
and now moving around in a recording the console plays (seek) and deleting recordings from the console, the video pads
pressed on the console, a channel offered to other software, an own mix on headphones 1, radio streaming to real Icecast,
SHOUTcast 2 and AzuraCast servers, the RTP and RTSP streams heard in VLC on the same computer, a mix of some channels sent to one output, and the
header of the VBAN intercom checked against the specification. Not tried yet on a console: virtual channels and their
effects, NDI, and anything on Windows or macOS. The files for the other Linux distributions and for the BSDs
were tried in containers or virtual machines, and the Windows and macOS files on test machines, all without a console.
The Windows and macOS files are not signed. Do not use it for the first time during a live show, and save your setup
first (Shows page, "Save the console as it is now").

OpenStentor is a free, open-source application for the RØDECaster Pro II. It shows the console live and lets you control
it from your computer, with a simple mode and an advanced mode, a command line and a local control socket. It is an
independent project, not made by RØDE. Details: [README](https://github.com/BaptGosse/OpenStentor#readme),
[what works today](https://github.com/BaptGosse/OpenStentor#what-works-today).

## What is new

0.6.0 was never released on its own: everything of it is in 0.7.0.

- **A Broadcast page**, after Computer, for the sound that leaves the computer, in tabs:
  - **Radio**: streaming to Icecast, SHOUTcast and AzuraCast, with the song that plays on the computer as the title.
  - **Local network**: sharing the sound by HTTP, RTP announced by SAP, RTSP and NDI, and a VBAN intercom both ways, with protection.
  - **Mixes**: a mixing desk with several mixes, one per output.
  - **Guests**: with VDO.Ninja.
- **An OBS page**, right after it, in two tabs:
  - **Scenes and pads**: scenes, studio mode and tally, and the video pads of the console driving OBS.
  - **Compositions**: a named list of steps that one press runs, from a pad, a shortcut, the phone, Companion, the command line or the API.
- **Virtual channels** (Computer, Virtual channels): a microphone made of the channels you choose, with eight effects in
  the order you like, noise reduction among them, for Discord, OBS or a call. On Windows and macOS it needs a virtual
  cable (VB-CABLE, BlackHole).
- **Pages that say what they do**: each output of the Mixes page says who hears it, the applications of the computer are
  compact lines with the ones that play first, the Microphones tab explains itself, and the settings read at one size.
- **Each channel offered to other software** through PipeWire, on Linux.
- **The console player**: play, pause, seek and delete recordings from the console. The console plays only on its own
  outputs, so "Listen on this computer" plays a copy here.
- **Recording on the computer** on Windows and macOS, and recording what the computer plays there (WASAPI loopback on
  Windows, a process tap or a virtual device on macOS).
- **Global shortcuts** on Windows, macOS and X11.
- **Several files dropped onto pads** at once, in name order.
- **Card health and safe eject** on the Recordings page.
- **The Companion module for Stream Deck**, attached to this release as `openstentor-companion-module.tgz`.
- **Undo of settings**, **names for screen readers** on the new controls, and the **API** for OBS, streaming, the
  network, mixes and compositions.
- **Security fixes in the network code.**
- **Firmware advice per system**: Settings, Firmware says to update on the console itself, and links to RØDE Central only
  on Windows and macOS.

Not tried on a real console: virtual channels, SHOUTcast, NDI, compositions, and anything on Windows or macOS with a
console. Tell us what does not work. The full list is in
[CHANGELOG.md](https://github.com/BaptGosse/OpenStentor/blob/main/CHANGELOG.md).

## Which file

Use a repository if there is one for your system: it updates OpenStentor with the rest. The commands are in the
[installation guide](https://github.com/BaptGosse/OpenStentor/blob/main/docs/install.md). The repositories have a new
address, [packages.baptgosse.eu](https://packages.baptgosse.eu), shared with other programs. If you added the
repository for an earlier version, your next update moves the computer there by itself; `dnf` asks once more to accept the key,
which is the same (`81F9713FF802032E525D7450016A27829811841F`). Not yet: Flathub, AUR, Homebrew, winget.

| System | Repository | File of this release |
|--------|------------|----------------------|
| Fedora, Nobara, Bazzite | rpm repository | `openstentor-0.7.0-1.fc44.x86_64.rpm` (or `aarch64`), then `sudo dnf install ./<file>` |
| Debian, Ubuntu, Mint, Pop!_OS | deb repository | `openstentor_0.7.0_amd64.deb` (`arm64`, `armhf`, `riscv64`, `i386`), then `sudo apt install ./<file>` |
| Arch, Manjaro, EndeavourOS | Arch repository | `openstentor-0.7.0-1-x86_64.pkg.tar.zst` (`aarch64`), then `sudo pacman -U ./<file>` |
| openSUSE Leap 16.0, Tumbleweed | rpm repository | `openstentor-0.7.0-1.suse.x86_64.rpm` (`aarch64`), then `sudo zypper install --allow-unsigned-rpm ./<file>`; tried in a container, without a console |
| RHEL 10, AlmaLinux, Rocky Linux, CentOS Stream | rpm repository | `openstentor-0.7.0-1.el10.x86_64.rpm` (`aarch64`), then `sudo dnf install ./<file>`; ffmpeg comes from EPEL; tried in a container, without a console |
| Any other Linux | none | `OpenStentor-0.7.0-x86_64.AppImage` (or `aarch64`): it cannot install the freeze guard, see the guide |
| Alpine, postmarketOS | none yet | `openstentor-0.7.0-r0.x86_64.apk` and `openstentor-openrc-0.7.0-r0.x86_64.apk` (`aarch64`), then `sudo apk add --allow-untrusted ./<files>`; or `openstentor-0.7.0-linux-musl-<processor>.tar.gz`; tried in a container, without a console |
| Void Linux | none yet | `openstentor-0.7.0_1.x86_64.xbps` (`aarch64`, `-musl`), see the guide; tried in a container, without a console |
| Slackware -current, Gentoo, Snap | none | `openstentor-0.7.0-x86_64-1_bg.txz`, the overlay `packaging/gentoo`, `openstentor_0.7.0_amd64.snap`: see the guide |
| NixOS, Nix | the flake | `nix run github:BaptGosse/OpenStentor`, and a module for NixOS in the guide |
| Flatpak, any distribution | none | `OpenStentor-0.7.0-x86_64.flatpak` (`aarch64`), with limits: see the guide |
| Windows 10, 11 | none | `openstentor-0.7.0-windows-setup.exe` for any processor, or the smaller `openstentor-0.7.0-windows-x86_64.msi` (`aarch64`, `i686`) |
| Windows 10, 11, without installing | none | for a USB stick or a computer where you may not install: `openstentor-0.7.0-windows-x86_64-portable.exe` (`aarch64`, `i686`), one file that keeps its settings in an `OpenStentor-data` folder beside itself, or `openstentor-0.7.0-windows-x86_64.zip`, which also holds the command line program (`bin\openstentor.exe`) |
| macOS 12 and later | none | `openstentor-0.7.0-macos-universal.dmg` |
| FreeBSD 14, 15 | none | `openstentor-0.7.0-freebsd14-amd64.pkg` (`freebsd14-aarch64`, `freebsd15-amd64`), then `sudo pkg add ./<file>`; tried in a virtual machine, without a console |
| OpenBSD, NetBSD, DragonFly | none | `openstentor-0.7.0-openbsd-x86_64.tar.gz` (`-netbsd-`, `-dragonfly-`), unpacked at the root with `sudo tar -xzf <file> -C /`; the interface opens with the simulated console only; tried in a virtual machine |

The Companion module for Stream Deck is `openstentor-companion-module.tgz`, from the folder of modules of Bitfocus Companion.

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

**OpenStentor 0.7.0 est une bêta.** Sur une RØDECaster Pro II en firmware 1.7.7, sous Linux x86-64, ont été essayés à la
main : couper le son, écouter, les faders virtuels, les pads, envoyer et enregistrer des sons sur les pads, couper et
exporter des enregistrements, et maintenant se déplacer dans un enregistrement lu par la console (seek) et supprimer des
enregistrements de la console, les pads vidéo pressés sur la console, une voie offerte aux autres logiciels, un mixage
propre au casque 1, la diffusion radio vers de vrais serveurs Icecast, SHOUTcast 2 et AzuraCast, les flux RTP et RTSP écoutés dans VLC
sur le même ordinateur, un mix de quelques voies envoyé à une seule sortie, et l’en-tête de l’interphone VBAN vérifié
contre la spécification. Pas encore essayés sur une console : les canaux virtuels et leurs effets, NDI, et
tout ce qui touche Windows ou macOS. Les fichiers des autres distributions Linux et des BSD ont été essayés dans des conteneurs ou des machines
virtuelles, et ceux de Windows et macOS sur des machines d’essai, tous sans console. Les fichiers Windows et macOS ne
sont pas signés (Windows et macOS les refusent d’abord : « Informations complémentaires » puis « Exécuter quand même »,
ou Réglages Système, Confidentialité et sécurité, « Ouvrir quand même »). Ne l’utilisez pas pour la première fois
pendant une émission en direct, et sauvegardez d’abord vos réglages (page Shows, enregistrer la console dans un fichier).

OpenStentor est une application libre et gratuite pour la RØDECaster Pro II. C’est un projet indépendant de RØDE.

Ce qui change (la 0.6.0 n’est jamais sortie seule : tout est dans la 0.7.0) :

- **une page Diffusion (Broadcast)**, après Ordinateur, pour le son qui sort de l’ordinateur : la radio (Icecast,
  SHOUTcast, AzuraCast), le partage sur le réseau local (HTTP, RTP annoncé par SAP, RTSP, NDI, interphone VBAN, avec
  protection), une table de mixage avec plusieurs mixes, un par sortie, et les invités avec VDO.Ninja ;
- **une page OBS**, juste après : les scènes, le mode studio, le tally, les pads vidéo de la console qui pilotent OBS, et
  des compositions, listes d’étapes qu’une pression lance ;
- **des canaux virtuels** (Ordinateur, Canaux virtuels) : un micro fait des voies que vous choisissez, avec huit effets
  dans l’ordre que vous voulez, dont la réduction de bruit, pour Discord, OBS ou un appel. Sous Windows et macOS, il
  faut un câble virtuel (VB-CABLE, BlackHole) ;
- **des pages qui disent ce qu’elles font** : chaque sortie de la page Mixages dit qui l’entend, les applications de
  l’ordinateur sont des lignes compactes, celles qui jouent en premier, l’onglet Micros s’explique, et les réglages se
  lisent à une seule taille ;
- **chaque voie offerte aux autres logiciels** par PipeWire, sous Linux ;
- **le lecteur de la console** : lecture, pause, déplacement et suppression des enregistrements de la console. La console
  ne joue que sur ses propres sorties : « Écouter sur cet ordinateur » joue donc une copie ici ;
- **l’enregistrement sur l’ordinateur** sous Windows et macOS, et celui de ce que l’ordinateur joue ;
- **des raccourcis clavier globaux** sous Windows, macOS et X11 ;
- **plusieurs fichiers déposés d’un coup sur les pads**, dans l’ordre des noms ;
- **l’état de la carte et son éjection sûre** dans la page Enregistrements ;
- **le module Companion pour Stream Deck**, joint à cette version : `openstentor-companion-module.tgz` ;
- **l’annulation des réglages**, **des noms pour les lecteurs d’écran** sur les nouvelles commandes, et **l’API** pour
  OBS, la diffusion, le réseau, les mixes et les compositions ;
- **des correctifs de sécurité** dans le code réseau ;
- **un conseil de firmware selon le système** : Réglages, Firmware dit de mettre à jour sur la console elle-même, et ne
  renvoie vers RØDE Central que sous Windows et macOS.

Pas encore essayés sur une vraie console : les canaux virtuels, SHOUTcast, NDI, les compositions, et tout ce qui touche
Windows ou macOS avec une console. Dites-nous ce qui ne marche pas.

Prenez le fichier de votre système dans le tableau ci-dessus, en commençant par les dépôts, qui mettent OpenStentor à
jour avec le système ; vérifiez-le avec `sha256sum -c SHA256SUMS --ignore-missing`. Les dépôts rpm, deb et Arch sont
décrits dans le guide d’installation. Pour désinstaller, passez par le gestionnaire de paquets ; les
réglages et les shows restent dans `~/.config/openstentor` et `~/.local/share/openstentor` (`%APPDATA%\openstentor`
sous Windows, ou `OpenStentor-data` à côté du programme portable) jusqu’à ce que vous les supprimiez. Pour signaler un
problème, ouvrez un ticket « Bug report » avec le rapport de diagnostic (Réglages, Diagnostic).
