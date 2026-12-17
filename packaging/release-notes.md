**OpenStentor 0.3.0 is a beta.** Muting, listening, the virtual faders, the pads, sending sounds to pads, recording a
sound onto a pad, and cutting and exporting recordings were tried by hand with a RØDECaster Pro II on firmware 1.7.7, on
Linux x86-64. Nothing that is new in this version has been seen on a real console yet. The Windows and macOS files were
installed and opened on test machines, without a console, and are not signed. Do not use it for the first time during a
live show, and save your setup first (Shows page, "Save the console as it is now").

OpenStentor is a free, open-source application for the RØDECaster Pro II. It shows the console live and lets you control
it from your computer, with a simple mode and an advanced mode, a command line and a local control socket. It is an
independent project, not made by RØDE. Details: [README](https://github.com/BaptGosse/OpenStentor#readme),
[what works today](https://github.com/BaptGosse/OpenStentor#what-works-today).

## What is new

The main additions:

- **Names for the channels.** Press the title of the Channels page, type "Alice" or "Guest" and press Enter: the name
  shows wherever the channel is named, and `openstentor channel Alice mute` finds it. It stays on your computer and is
  never written to the console.
- **Pads that act on your computer.** The editor of a trigger pad has "On this computer": play a sound (even into the
  stream), press a keyboard shortcut, run a command. It works while OpenStentor runs, and the shortcuts need a desktop
  with the RemoteDesktop portal (GNOME, KDE).
- **Profiles of a mix.** Save what an output plays under a name and bring it back on any output. It asks first, and
  tells you what would change.

Also new:

- Wireless microphones: whether a transmitter is connected, its battery, mute and recording, as far as the console says.
  Network, Bluetooth, calls and the date are shown with what to do when nothing is connected. All of it is read only.
- A sample rate for exports (as recorded, 44.1 or 48 kHz) in advanced mode.
- The size of the reverb and the type of the robot voice of an effect pad, under test: they stay off until Settings,
  Under test, is switched on.
- A look that keeps its round shapes and flat colours without a graphics card, and a few details: a unity mark on the
  faders, "-100 ms" and "+100 ms" keys for the output delay, a track for the progress of a pad.

The full list is in [CHANGELOG.md](https://github.com/BaptGosse/OpenStentor/blob/main/CHANGELOG.md).

## Which file

Use a repository if there is one for your system: it updates OpenStentor with the rest. The commands are in the
[installation guide](https://github.com/BaptGosse/OpenStentor/blob/main/docs/install.md). The repositories have a new
address, [packages.baptgosse.eu](https://packages.baptgosse.eu), shared with other programs. If you added the
repository for the 0.2.0, your next update moves the computer there by itself; `dnf` asks once more to accept the key,
which is the same (`81F9713FF802032E525D7450016A27829811841F`). Not yet: Flathub, AUR, Homebrew, winget.

| System | Repository | File of this release |
|--------|------------|----------------------|
| Fedora, Nobara, Bazzite | rpm repository | `openstentor-0.3.0-1.*.x86_64.rpm` (or `aarch64`), then `sudo dnf install ./<file>` |
| Debian, Ubuntu, Mint, Pop!_OS | deb repository | `openstentor_0.3.0_amd64.deb` (`arm64`, `armhf`, `riscv64`, `i386`), then `sudo apt install ./<file>` |
| Arch, Manjaro, EndeavourOS | Arch repository | `openstentor-0.3.0-1-x86_64.pkg.tar.zst` (`aarch64`), then `sudo pacman -U ./<file>` |
| openSUSE Leap 16.0, Tumbleweed | none yet | `openstentor-0.4.0-1.suse.x86_64.rpm` (`aarch64`), then `sudo zypper install --allow-unsigned-rpm ./<file>`; tried in a container, without a console |
| RHEL 10, AlmaLinux, Rocky Linux, CentOS Stream | none yet | `openstentor-0.4.0-1.el10.x86_64.rpm` (`aarch64`), then `sudo dnf install ./<file>`; ffmpeg comes from EPEL; tried in a container, without a console |
| Any other Linux | none | `OpenStentor-0.3.0-x86_64.AppImage` (or `aarch64`): it cannot install the freeze guard, see the guide |
| Alpine, postmarketOS | none yet | `openstentor-0.4.0-r0.x86_64.apk` and `openstentor-openrc-0.4.0-r0.x86_64.apk` (`aarch64`), then `sudo apk add --allow-untrusted ./<files>`; or `openstentor-0.3.0-linux-musl-<processor>.tar.gz`; tried in a container, without a console |
| Void Linux | none yet | `openstentor-0.4.0_1.x86_64.xbps` (`aarch64`, `-musl`), see the guide; tried in a container, without a console |
| Slackware -current, Gentoo, Mageia, Snap | none | `openstentor-0.4.0-x86_64-1_bg.txz`, the overlay `packaging/gentoo`, the rpm of Fedora on Mageia 10, `openstentor_0.4.0_amd64.snap`: see the guide |
| NixOS, Nix | the flake | `nix run github:BaptGosse/OpenStentor`, and a module for NixOS in the guide |
| Flatpak, any distribution | none | `OpenStentor-0.4.0-x86_64.flatpak` (`aarch64`), with limits: see the guide |
| Windows 10, 11 | none | `openstentor-0.3.0-windows-setup.exe` for any processor, or the smaller `openstentor-0.3.0-windows-x86_64.msi` (`aarch64`, `i686`) |
| Windows 10, 11, without installing | none | for a USB stick or a computer where you may not install: `openstentor-0.3.0-windows-x86_64-portable.exe` (`aarch64`, `i686`), one file that keeps its settings in an `OpenStentor-data` folder beside itself, or `openstentor-0.3.0-windows-x86_64.zip`, which also holds the command line program (`bin\openstentor.exe`) |
| macOS 12 and later | none | `openstentor-0.3.0-macos-universal.dmg` |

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

**OpenStentor 0.3.0 est une bêta.** Couper le son, écouter, les faders virtuels, les pads, envoyer des sons sur les
pads, enregistrer un son sur un pad, et couper et exporter des enregistrements ont été essayés à la main avec une
RØDECaster Pro II en firmware 1.7.7, sous Linux x86-64. Rien de ce qui est nouveau dans cette version n'a encore été vu
sur une vraie console. Les fichiers Windows et macOS ont été installés et ouverts sur des machines d'essai, sans
console, et ne sont pas signés (Windows et macOS les refusent d'abord : « Informations complémentaires » puis
« Exécuter quand même », ou Réglages Système, Confidentialité et sécurité, « Ouvrir quand même »). Ne l'utilisez pas
pour la première fois pendant une émission en direct, et sauvegardez d'abord vos réglages (page Shows, enregistrer la
console dans un fichier).

OpenStentor est une application libre et gratuite pour la RØDECaster Pro II. C'est un projet indépendant de RØDE.

Les principales nouveautés :

- des noms pour les voies : cliquez sur le titre de la page Voies, tapez « Alice » ou « Invité », validez ; le nom
  s'affiche partout où la voie est nommée, et `openstentor channel Alice mute` la trouve. Il reste sur votre ordinateur
  et n'est jamais écrit sur la console ;
- des pads qui agissent sur votre ordinateur : jouer un son (même dans le stream), appuyer sur un raccourci clavier,
  lancer une commande. Cela marche tant qu'OpenStentor tourne, et les raccourcis demandent un bureau avec le portail
  RemoteDesktop (GNOME, KDE) ;
- des profils de mixage : enregistrez ce que joue une sortie sous un nom et rappelez-le sur n'importe quelle sortie.
  L'application demande d'abord, et dit ce qui changerait.

Et aussi : les micros sans fil (connecté ou non, batterie, coupure du son et enregistrement, dans la mesure où la
console les envoie) ; le réseau, le Bluetooth, les appels et la date, affichés avec ce qu'il faut faire quand rien
n'est connecté, le tout en lecture seule ; une fréquence d'échantillonnage pour les exports (telle qu'enregistrée,
44,1 ou 48 kHz) en mode avancé ; la taille de la réverbération et la voix de robot d'un pad d'effets, en test
(désactivées tant que Réglages, En test, n'est pas activé) ; un aspect qui garde ses formes rondes et ses aplats de
couleur sans carte graphique. La liste complète est dans le CHANGELOG.

Prenez le fichier de votre système dans le tableau ci-dessus, en commençant par les dépôts, qui mettent OpenStentor à
jour avec le système ; vérifiez-le avec `sha256sum -c SHA256SUMS --ignore-missing`. Les dépôts rpm, deb et Arch sont
décrits dans le guide d'installation. Pour désinstaller, passez par le gestionnaire de paquets ; les
réglages et les shows restent dans `~/.config/openstentor` et `~/.local/share/openstentor` (`%APPDATA%\openstentor`
sous Windows) jusqu'à ce que vous les supprimiez. Pour signaler un problème, ouvrez un ticket « Bug report » avec le
rapport de diagnostic (Réglages, Diagnostic).
