**OpenStentor 0.1.0 is a beta.** Little of it has been confirmed on a real console: the Linux x86-64 build was tried
with a RØDECaster Pro II, nothing else was. The Windows and macOS files have never been started on a real machine,
and are not signed. Do not use it for the first time during a live show, and save your setup first (Shows page,
"Save the console as it is now").

OpenStentor is a free, native companion for the RØDECaster Pro II: see the console live and set it from your
computer, with a simple mode and an advanced mode, a command line and a local control socket. It is an independent
project, not made by RØDE. Details: [README](https://github.com/BaptGosse/OpenStentor#readme),
[what works today](https://github.com/BaptGosse/OpenStentor#what-works-today).

## Which file

| System | File |
|--------|------|
| Fedora, Nobara, Bazzite | `openstentor-0.1.0-1.*.x86_64.rpm` (or `aarch64`), then `sudo dnf install ./<file>` |
| Debian, Ubuntu, Mint, Pop!_OS | `openstentor_0.1.0_amd64.deb` (`arm64`, `armhf`, `riscv64`, `i386`), then `sudo apt install ./<file>` |
| Arch, Manjaro, EndeavourOS | see the [installation guide](https://github.com/BaptGosse/OpenStentor/blob/main/docs/install.md#short-path-per-distribution) |
| Any other Linux | `OpenStentor-0.1.0-x86_64.AppImage` (or `aarch64`): it cannot install the freeze guard, see the guide |
| Alpine, postmarketOS | `openstentor-0.1.0-linux-musl-<processor>.tar.gz` |
| Windows 10, 11 | `openstentor-0.1.0-windows-x86_64.msi` (`aarch64`, `i686`, or the `.zip`) |
| macOS 12 and later | `openstentor-0.1.0-macos-universal.dmg` |

The rpm, deb and Arch repositories, which update OpenStentor with the system, come in the next days. Not yet: Flatpak,
AUR, Homebrew, winget.

Check the files: `sha256sum -c SHA256SUMS --ignore-missing`. Each one also carries a build provenance
attestation: `gh attestation verify <file> --repo BaptGosse/OpenStentor`.

Windows shows "Windows protected your PC": choose "More info", then "Run anyway". macOS refuses the first opening:
System Settings, Privacy and Security, "Open Anyway". Both are expected: the files are not signed.

## Coming back

The application writes its settings, shows and state in your own folders only: on Linux `~/.config/openstentor`,
`~/.local/share/openstentor` and `~/.local/state/openstentor`, on Windows `%APPDATA%\openstentor`. It changes the
console only when you ask it to. To uninstall, use the package manager (`dnf remove openstentor`,
`apt remove openstentor`, `pacman -R openstentor`), the Windows settings, or put the application in the trash; delete
those folders if you want to forget everything. The freeze guard of a console that is plugged in keeps running
until you unplug it, so that the console does not freeze. More: the
[installation guide](https://github.com/BaptGosse/OpenStentor/blob/main/docs/install.md#uninstalling).

## Reporting

[Open an issue](https://github.com/BaptGosse/OpenStentor/issues/new/choose) and choose "Bug report": the form asks
for your system, the console and its firmware, and the diagnostics report (Settings, Diagnostics, "Copy
diagnostics"), which holds no personal data. Never attach a show or a backup: they can hold passwords. Security
problems are reported in private: see SECURITY.md.

## En français

**OpenStentor 0.1.0 est une bêta.** Peu de choses ont été confirmées sur une vraie console : seule la version
Linux x86-64 a été essayée avec une RØDECaster Pro II. Les fichiers Windows et macOS n'ont jamais été lancés sur une
vraie machine et ne sont pas signés (Windows et macOS les refusent d'abord : « Informations complémentaires » puis
« Exécuter quand même », ou Réglages Système, Confidentialité et sécurité, « Ouvrir quand même »). Ne l'utilisez pas
pour la première fois pendant une émission en direct, et sauvegardez d'abord vos réglages (page Shows, enregistrer la
console dans un fichier).

C'est un compagnon libre et natif de la RØDECaster Pro II, indépendant de RØDE. Prenez le fichier de votre système
dans le tableau ci-dessus ; vérifiez-le avec `sha256sum -c SHA256SUMS --ignore-missing`. Les dépôts rpm, deb et Arch
arrivent dans les prochains jours. Pour revenir en arrière, désinstallez avec le gestionnaire de paquets ; les
réglages et les shows restent dans `~/.config/openstentor` et `~/.local/share/openstentor` (`%APPDATA%\openstentor`
sous Windows) jusqu'à ce que vous les supprimiez. Pour signaler un problème, ouvrez un ticket « Bug report » avec le
rapport de diagnostic (Réglages, Diagnostic).
