**OpenStentor 0.5.0 is a beta.** Muting, listening, the virtual faders, the pads, sending sounds to pads, recording a
sound onto a pad, and cutting and exporting recordings were tried by hand with a RØDECaster Pro II on firmware 1.7.7, on
Linux x86-64. Nothing that came with 0.4.0 or 0.5.0 has been tried on a real console yet. The files for the other Linux
distributions and for the BSDs were tried in containers or virtual machines, and the Windows and macOS files on test
machines, all without a console. The Windows and macOS files are not signed. Do not use it for the first time during a
live show, and save your setup first (Shows page, "Save the console as it is now").

OpenStentor is a free, open-source application for the RØDECaster Pro II. It shows the console live and lets you control
it from your computer, with a simple mode and an advanced mode, a command line and a local control socket. It is an
independent project, not made by RØDE. Details: [README](https://github.com/BaptGosse/OpenStentor#readme),
[what works today](https://github.com/BaptGosse/OpenStentor#what-works-today).

## What is new

- **A notice of new versions**, off until you turn it on. In About, "Look for a new version" asks the site once, and
  "Look once a day" does it by itself, never during a recording. It says something only when a version is out, and
  sends nothing but the name `OpenStentor`. If OpenStentor came from one of our repositories, it tells you that your
  package manager will bring the update.
- **The size of the interface**, from 90 to 175 %, in Settings, Appearance and language, or with Ctrl and plus, Ctrl and
  minus, Ctrl and 0.
- **More contrast**: stronger text, edges and focus ring, on by itself when your system asks for it.
- **The keyboard alone** should now be enough on every page, and the controls have names for screen readers. Neither has
  been tried by a person yet: tell us what is missing.

What 0.4.0 and 0.4.1 brought, for those who come from an earlier version: a soundboard on your computer, channels
arranged by dragging, a setup guide, a portable program for Windows, and files and repositories for more systems. The
[notes of 0.4.0](https://github.com/BaptGosse/OpenStentor/releases/tag/v0.4.0) and
[of 0.4.1](https://github.com/BaptGosse/OpenStentor/releases/tag/v0.4.1) tell the rest, and the full list is in
[CHANGELOG.md](https://github.com/BaptGosse/OpenStentor/blob/main/CHANGELOG.md).

## Which file

Use a repository if there is one for your system: it updates OpenStentor with the rest. The commands are in the
[installation guide](https://github.com/BaptGosse/OpenStentor/blob/main/docs/install.md). The repositories have a new
address, [packages.baptgosse.eu](https://packages.baptgosse.eu), shared with other programs. If you added the
repository for an earlier version, your next update moves the computer there by itself; `dnf` asks once more to accept the key,
which is the same (`81F9713FF802032E525D7450016A27829811841F`). Not yet: Flathub, AUR, Homebrew, winget.

| System | Repository | File of this release |
|--------|------------|----------------------|
| Fedora, Nobara, Bazzite | rpm repository | `openstentor-0.5.0-1.fc44.x86_64.rpm` (or `aarch64`), then `sudo dnf install ./<file>` |
| Debian, Ubuntu, Mint, Pop!_OS | deb repository | `openstentor_0.5.0_amd64.deb` (`arm64`, `armhf`, `riscv64`, `i386`), then `sudo apt install ./<file>` |
| Arch, Manjaro, EndeavourOS | Arch repository | `openstentor-0.5.0-1-x86_64.pkg.tar.zst` (`aarch64`), then `sudo pacman -U ./<file>` |
| openSUSE Leap 16.0, Tumbleweed | rpm repository | `openstentor-0.5.0-1.suse.x86_64.rpm` (`aarch64`), then `sudo zypper install --allow-unsigned-rpm ./<file>`; tried in a container, without a console |
| RHEL 10, AlmaLinux, Rocky Linux, CentOS Stream | rpm repository | `openstentor-0.5.0-1.el10.x86_64.rpm` (`aarch64`), then `sudo dnf install ./<file>`; ffmpeg comes from EPEL; tried in a container, without a console |
| Any other Linux | none | `OpenStentor-0.5.0-x86_64.AppImage` (or `aarch64`): it cannot install the freeze guard, see the guide |
| Alpine, postmarketOS | none yet | `openstentor-0.5.0-r0.x86_64.apk` and `openstentor-openrc-0.5.0-r0.x86_64.apk` (`aarch64`), then `sudo apk add --allow-untrusted ./<files>`; or `openstentor-0.5.0-linux-musl-<processor>.tar.gz`; tried in a container, without a console |
| Void Linux | none yet | `openstentor-0.5.0_1.x86_64.xbps` (`aarch64`, `-musl`), see the guide; tried in a container, without a console |
| Slackware -current, Gentoo, Snap | none | `openstentor-0.5.0-x86_64-1_bg.txz`, the overlay `packaging/gentoo`, `openstentor_0.5.0_amd64.snap`: see the guide |
| NixOS, Nix | the flake | `nix run github:BaptGosse/OpenStentor`, and a module for NixOS in the guide |
| Flatpak, any distribution | none | `OpenStentor-0.5.0-x86_64.flatpak` (`aarch64`), with limits: see the guide |
| Windows 10, 11 | none | `openstentor-0.5.0-windows-setup.exe` for any processor, or the smaller `openstentor-0.5.0-windows-x86_64.msi` (`aarch64`, `i686`) |
| Windows 10, 11, without installing | none | for a USB stick or a computer where you may not install: `openstentor-0.5.0-windows-x86_64-portable.exe` (`aarch64`, `i686`), one file that keeps its settings in an `OpenStentor-data` folder beside itself, or `openstentor-0.5.0-windows-x86_64.zip`, which also holds the command line program (`bin\openstentor.exe`) |
| macOS 12 and later | none | `openstentor-0.5.0-macos-universal.dmg` |
| FreeBSD 14, 15 | none | `openstentor-0.5.0-freebsd14-amd64.pkg` (`freebsd14-aarch64`, `freebsd15-amd64`), then `sudo pkg add ./<file>`; tried in a virtual machine, without a console |
| OpenBSD, NetBSD, DragonFly | none | `openstentor-0.5.0-openbsd-x86_64.tar.gz` (`-netbsd-`, `-dragonfly-`), unpacked at the root with `sudo tar -xzf <file> -C /`; the interface opens with the simulated console only; tried in a virtual machine |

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

**OpenStentor 0.5.0 est une bêta.** Couper le son, écouter, les faders virtuels, les pads, envoyer des sons sur les
pads, enregistrer un son sur un pad, et couper et exporter des enregistrements ont été essayés à la main avec une
RØDECaster Pro II en firmware 1.7.7, sous Linux x86-64. Rien de ce qui est arrivé avec la 0.4.0 ou la 0.5.0 n’a encore
été essayé sur une vraie console. Les fichiers des autres distributions Linux et des BSD ont été essayés dans des
conteneurs ou des machines virtuelles, et ceux de Windows et macOS sur des machines d’essai, tous sans console. Les
fichiers Windows et macOS ne sont pas signés (Windows et macOS les refusent d’abord : « Informations complémentaires »
puis « Exécuter quand même », ou Réglages Système, Confidentialité et sécurité, « Ouvrir quand même »). Ne l’utilisez
pas pour la première fois pendant une émission en direct, et sauvegardez d’abord vos réglages (page Shows, enregistrer
la console dans un fichier).

OpenStentor est une application libre et gratuite pour la RØDECaster Pro II. C’est un projet indépendant de RØDE.

Ce qui change :

- **un avis de nouvelle version**, désactivé tant que vous ne l’activez pas. Dans À propos, « Chercher une nouvelle
  version » demande une fois au site, et « Chercher une fois par jour » le fait tout seul, jamais pendant un
  enregistrement. Il ne dit quelque chose que si une version est sortie, et n’envoie rien d’autre que le nom
  `OpenStentor`. Si OpenStentor vient d’un de nos dépôts, il vous dit que votre gestionnaire de paquets apportera la
  mise à jour ;
- **la taille de l’interface**, de 90 à 175 %, dans Réglages, Apparence et langue, ou avec Ctrl et plus, Ctrl et moins,
  Ctrl et 0 ;
- **plus de contraste** : texte, bords et contour de focus plus marqués, activé tout seul quand votre système le demande ;
- **le clavier seul** devrait maintenant suffire sur toutes les pages, et les commandes ont des noms pour les lecteurs
  d’écran. Personne n’a encore essayé ni l’un ni l’autre : dites-nous ce qui manque.

Ce que la 0.4.0 et la 0.4.1 ont apporté (une table de sons sur l’ordinateur, des voies à glisser, un guide de
configuration, un programme portable pour Windows, des fichiers et des dépôts pour plus de systèmes) est décrit dans
[les notes de la 0.4.0](https://github.com/BaptGosse/OpenStentor/releases/tag/v0.4.0) et
[de la 0.4.1](https://github.com/BaptGosse/OpenStentor/releases/tag/v0.4.1).

Prenez le fichier de votre système dans le tableau ci-dessus, en commençant par les dépôts, qui mettent OpenStentor à
jour avec le système ; vérifiez-le avec `sha256sum -c SHA256SUMS --ignore-missing`. Les dépôts rpm, deb et Arch sont
décrits dans le guide d’installation. Pour désinstaller, passez par le gestionnaire de paquets ; les
réglages et les shows restent dans `~/.config/openstentor` et `~/.local/share/openstentor` (`%APPDATA%\openstentor`
sous Windows, ou `OpenStentor-data` à côté du programme portable) jusqu’à ce que vous les supprimiez. Pour signaler un
problème, ouvrez un ticket « Bug report » avec le rapport de diagnostic (Réglages, Diagnostic).
