**OpenStentor 0.2.0 is a beta.** Little of it has been confirmed on a real console: the Linux x86-64 build was tried
with a RØDECaster Pro II, nothing else was. The Windows and macOS files were installed and opened on test machines,
without a console, and are not signed. Do not use it for the first time during a live show, and save your setup first (Shows page,
"Save the console as it is now").

OpenStentor is a free, native companion for the RØDECaster Pro II: see the console live and set it from your
computer, with a simple mode and an advanced mode, a command line and a local control socket. It is an independent
project, not made by RØDE. Details: [README](https://github.com/BaptGosse/OpenStentor#readme),
[what works today](https://github.com/BaptGosse/OpenStentor#what-works-today).

## What is new

- The application speaks nine languages: English, French, German, Dutch, Italian, Spanish, Chinese, Russian and
  Danish. It follows your computer; Settings, Appearance and language changes it at once.
- Pads: record a sound on the computer from what the console sends, cut it and put it on a pad.
- Recordings on the computer: listen from any place, cut the start, the end or a passage without touching the
  original, rename, delete to the trash, and export for podcasts or video sites with title, cover and chapters.
- A few desktop notifications, each with its switch, and global keyboard shortcuts where your desktop offers them
  (GNOME 48 and later, KDE). The list is in [CHANGELOG.md](https://github.com/BaptGosse/OpenStentor/blob/main/CHANGELOG.md).
- New commands: `openstentor record toggle`, `mute-all` and `pad shown`.
- **Windows: 0.1.0 closed as soon as it was opened. This version corrects it**, with a real installer in nine languages
  that replaces 0.1.0 and keeps your shows.

None of this has been seen on a real console yet: it was written against the simulated one.

## Which file

| System | File |
|--------|------|
| Fedora, Nobara, Bazzite | `openstentor-0.2.0-1.*.x86_64.rpm` (or `aarch64`), then `sudo dnf install ./<file>` |
| Debian, Ubuntu, Mint, Pop!_OS | `openstentor_0.2.0_amd64.deb` (`arm64`, `armhf`, `riscv64`, `i386`), then `sudo apt install ./<file>` |
| Arch, Manjaro, EndeavourOS | `openstentor-0.2.0-1-x86_64.pkg.tar.zst` (`aarch64`), then `sudo pacman -U ./<file>` |
| Any other Linux | `OpenStentor-0.2.0-x86_64.AppImage` (or `aarch64`): it cannot install the freeze guard, see the guide |
| Alpine, postmarketOS | `openstentor-0.2.0-linux-musl-<processor>.tar.gz` |
| Windows 10, 11 | `openstentor-0.2.0-windows-setup.exe` for any processor, or the smaller `openstentor-0.2.0-windows-x86_64.msi` (`aarch64`, `i686`) |
| macOS 12 and later | `openstentor-0.2.0-macos-universal.dmg` |

The rpm, deb and Arch repositories, which update OpenStentor with the system, are described in the
[installation guide](https://github.com/BaptGosse/OpenStentor/blob/main/docs/install.md). Not yet: Flatpak, AUR,
Homebrew, winget.

Check the files: `sha256sum -c SHA256SUMS --ignore-missing`. Each one also carries a build provenance
attestation: `gh attestation verify <file> --repo BaptGosse/OpenStentor`.

Windows shows "Windows protected your PC": choose "More info", then "Run anyway". macOS refuses the first opening:
System Settings, Privacy and Security, "Open Anyway". Both are expected: the files are not signed.

## Coming back

The application writes its settings, shows and state in your own folders only (on Linux `~/.config/openstentor`,
`~/.local/share/openstentor` and `~/.local/state/openstentor`, on Windows `%APPDATA%\openstentor`) and changes the
console only when you ask it to. To uninstall, use the package manager or the Windows settings; the folders stay
until you delete them. The freeze guard of a plugged console keeps running until you unplug it. More: the
[installation guide](https://github.com/BaptGosse/OpenStentor/blob/main/docs/install.md#uninstalling).

## Reporting

[Open an issue](https://github.com/BaptGosse/OpenStentor/issues/new/choose) and choose "Bug report": the form asks
for your system, the console and its firmware, and the diagnostics report (Settings, Diagnostics, "Copy
diagnostics"), which holds no personal data. Never attach a show or a backup: they can hold passwords. Security
problems are reported in private: see SECURITY.md.

## En français

**OpenStentor 0.2.0 est une bêta.** Peu de choses ont été confirmées sur une vraie console : seule la version
Linux x86-64 a été essayée avec une RØDECaster Pro II. Les fichiers Windows et macOS ont été installés et ouverts
sur des machines d'essai, sans console, et ne sont pas signés (Windows et macOS les refusent d'abord : « Informations complémentaires » puis
« Exécuter quand même », ou Réglages Système, Confidentialité et sécurité, « Ouvrir quand même »). Ne l'utilisez pas
pour la première fois pendant une émission en direct, et sauvegardez d'abord vos réglages (page Shows, enregistrer la
console dans un fichier).

C'est un compagnon libre et natif de la RØDECaster Pro II, indépendant de RØDE.

Nouveautés :

- l'application parle neuf langues (anglais, français, allemand, néerlandais, italien, espagnol, chinois, russe et
  danois) ; elle suit votre ordinateur, et Réglages, Apparence et langue la change aussitôt ;
- pads : enregistrer un son sur l'ordinateur à partir de ce que la console envoie, le couper et le poser sur un pad ;
- enregistrements sur l'ordinateur : écouter depuis n'importe quel endroit, couper le début, la fin ou un passage
  sans toucher à l'original, renommer, mettre à la corbeille, et exporter pour les podcasts ou les sites de vidéo avec
  titre, pochette et chapitres ;
- quelques notifications du bureau, chacune avec son interrupteur, et des raccourcis clavier globaux là où votre bureau
  les propose (GNOME 48 et suivants, KDE) ;
- nouvelles commandes : `openstentor record toggle`, `mute-all` et `pad shown`.

Rien de cela n'a encore été vu sur une vraie console : tout a été écrit contre la console simulée.

Prenez le fichier de votre système dans le tableau ci-dessus ; vérifiez-le avec `sha256sum -c SHA256SUMS
--ignore-missing`. Les dépôts rpm, deb et Arch sont décrits dans le guide d'installation. Pour revenir en arrière,
désinstallez avec le gestionnaire de paquets ; les réglages et les shows restent dans `~/.config/openstentor` et
`~/.local/share/openstentor` (`%APPDATA%\openstentor` sous Windows) jusqu'à ce que vous les supprimiez. Pour signaler
un problème, ouvrez un ticket « Bug report » avec le rapport de diagnostic (Réglages, Diagnostic).
