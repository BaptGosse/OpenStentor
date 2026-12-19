# OpenStentor installieren

**Dies ist eine Beta-Version (0.7.0).** Die Pakete sind erschienen, aber nur wenig davon wurde an einer echten Konsole bestätigt, und die Windows-, macOS- und BSD-Dateien wurden bisher nur auf Testrechnern geöffnet, ohne Konsole. Benutze sie nicht zum ersten Mal während einer Live-Sendung, und sichere zuerst deine Einstellungen. Am kürzesten geht es mit dem unten beschriebenen Repository für rpm, deb oder Arch: OpenStentor wird dann mit dem System aktualisiert. Alle Dateien liegen auch auf der [Seite der Versionen](https://github.com/BaptGosse/OpenStentor/releases).

[Windows](#windows), [macOS](#macos), [FreeBSD](#freebsd), [OpenBSD, NetBSD und DragonFly](#openbsd-netbsd-and-dragonfly) oder Linux weiter unten. Was auf welchem System funktioniert, steht in
[platforms.md](platforms.md).

## Dateinamen

Jede Version hat eine Datei pro System und Prozessor. Die Namen behalten immer dieselbe Form, damit sich ein Download-Button
aus System und Prozessor berechnen lässt:

| System | Prozessor | Bevorzugte Datei | Weitere Dateien |
|--------|-----------|------------------|-----------------|
| Windows 10, 11 | x86-64 | `openstentor-<version>-windows-x86_64.msi` | `openstentor-<version>-windows-setup.exe`, jeder Prozessor; `openstentor-<version>-windows-x86_64-portable.exe` und `openstentor-<version>-windows-x86_64.zip`, ohne Installation |
| Windows 11 | ARM64 | `openstentor-<version>-windows-aarch64.msi` | dieselbe `-windows-setup.exe`; `-windows-aarch64-portable.exe` und `-windows-aarch64.zip` |
| Windows 10 | 32-Bit-x86 | `openstentor-<version>-windows-i686.msi` | dieselbe `-windows-setup.exe`; `-windows-i686-portable.exe` und `-windows-i686.zip` |
| Windows 10, 11 | alle drei | `openstentor-<version>-windows.msixbundle`, erst wenn sie signiert ist | `openstentor-<version>-windows.appinstaller` daneben |
| macOS 12 und neuer | Apple Silicon und Intel | `openstentor-<version>-macos-universal.dmg` | |
| Linux, glibc 2.35 und neuer | x86-64 | `OpenStentor-<version>-x86_64.AppImage` | `openstentor_<version>_amd64.deb`, `openstentor-<version>-1.fc44.x86_64.rpm`, `openstentor-<version>-1.el10.x86_64.rpm`, `openstentor-<version>-1.suse.x86_64.rpm`, `openstentor-<version>-linux-x86_64.tar.gz`, `openstentor-<version>-1-x86_64.pkg.tar.zst`, `OpenStentor-<version>-x86_64.flatpak`, `openstentor_<version>_amd64.snap`, `openstentor-<version>_1.x86_64.xbps`, `openstentor-<version>_1.x86_64-musl.xbps`, `openstentor-<version>-x86_64-1_bg.txz` |
| Linux, glibc 2.35 und neuer | ARM64 | `OpenStentor-<version>-aarch64.AppImage` | `openstentor_<version>_arm64.deb`, `openstentor-<version>-1.fc44.aarch64.rpm`, `openstentor-<version>-1.el10.aarch64.rpm`, `openstentor-<version>-1.suse.aarch64.rpm`, `openstentor-<version>-linux-aarch64.tar.gz`, `openstentor-<version>-1-aarch64.pkg.tar.zst`, `OpenStentor-<version>-aarch64.flatpak`, `openstentor_<version>_arm64.snap`, `openstentor-<version>_1.aarch64.xbps`, `openstentor-<version>_1.aarch64-musl.xbps` |
| Linux, glibc 2.35 und neuer | ARMv7 mit Hardware-Gleitkommaeinheit | `openstentor_<version>_armhf.deb` | `openstentor-<version>-linux-armv7.tar.gz` |
| Linux, glibc 2.35 und neuer | RISC-V 64 | `openstentor_<version>_riscv64.deb` | `openstentor-<version>-linux-riscv64.tar.gz` |
| Linux, glibc 2.35 und neuer | 32-Bit-x86 | `openstentor_<version>_i386.deb` | `openstentor-<version>-linux-i686.tar.gz` |
| Linux, musl (Alpine 3.24 und neuer) | x86-64 | `openstentor-<version>-linux-musl-x86_64.tar.gz` | `openstentor-<version>-r0.x86_64.apk`, `openstentor-openrc-<version>-r0.x86_64.apk` |
| Linux, musl (Alpine 3.24 und neuer) | ARM64 | `openstentor-<version>-linux-musl-aarch64.tar.gz` | `openstentor-<version>-r0.aarch64.apk`, `openstentor-openrc-<version>-r0.aarch64.apk` |
| FreeBSD 14 | x86-64 | `openstentor-<version>-freebsd14-amd64.pkg` | |
| FreeBSD 14 | ARM64 | `openstentor-<version>-freebsd14-aarch64.pkg` | |
| FreeBSD 15 | x86-64 | `openstentor-<version>-freebsd15-amd64.pkg` | |
| OpenBSD, NetBSD, DragonFly | x86-64 | `openstentor-<version>-openbsd-x86_64.tar.gz` | `-netbsd-` und `-dragonfly-` statt `-openbsd-` |

`<version>` hat kein vorangestelltes `v`. Die Archive für Linux enthalten einen Ordner `usr`, der im Wurzelverzeichnis entpackt wird:
`sudo tar -xzf openstentor-<version>-linux-<processor>.tar.gz -C /`.

## Windows

Windows 10 und 11 sind die einzigen Windows-Versionen, für die OpenStentor gebaut wird: Rust braucht seit 1.78 Windows 10, und das
Programm wurde nie auf etwas Älterem getestet.

Es gibt drei Wege der Installation, mit gleichem Aussehen und gleichem Ergebnis:

- **Die `.msi`** (empfohlen): Öffne sie und folge dem Assistenten. Er fragt nach dem Ordner und danach, ob eine Verknüpfung im
  Startmenü und auf dem Desktop sowie der Befehl `openstentor` in neuen Terminals angelegt werden sollen, und bietet am Ende an,
  OpenStentor zu öffnen. Er spricht die Sprache von Windows: Englisch, Französisch, Deutsch, Spanisch, Italienisch, Niederländisch,
  Russisch, Chinesisch (vereinfacht) und Dänisch. Eine ältere Version, auch 0.1.0, wird ersetzt, und unter Installierte Apps bleibt ein Eintrag.
- **Die `-windows-setup.exe`**: eine Datei für alle drei Prozessoren. Sie wählt die passende MSI, zeigt dieselben Seiten in denselben
  Sprachen und installiert sie. Entfernt wird sie unter Installierte Apps, wie die MSI, die dort der einzige Eintrag bleibt.
  Sie ist etwa dreimal so groß, weil sie alle drei enthält.

Zwei weitere brauchen keine Installation, für einen USB-Stick oder einen Computer, auf dem du nichts installieren darfst:

- **Das portable Programm**, `openstentor-<version>-windows-<processor>-portable.exe`: eine einzelne Datei, für alle, die nichts weiter wollen. Öffne sie dort, wo sie liegt. Sie legt Einstellungen, Shows, Aufnahmen und Cache in einem Ordner `OpenStentor-data` neben sich ab und schreibt nichts nach `%APPDATA%`, `%LOCALAPPDATA%` oder in die Registry. Was du löschst, kommt in den Ordner `Trash` darin, den du selbst leerst. Kann sie dort nicht schreiben (schreibgeschütztes Laufwerk, Program Files), sagt sie es und nimmt die üblichen Ordner. Läuft schon eine andere Kopie von OpenStentor, antwortet diese, und das portable Programm sagt es: Beende zuerst die andere. Sie kann nicht mit Windows starten, ihre Benachrichtigungen erscheinen unter dem Namen Windows PowerShell, und Windows blockiert sie wie die anderen Dateien, weil sie nicht signiert ist (siehe unten).
- **Die `.zip`**: Entpacke sie an einem beliebigen Ort und öffne `OpenStentor.exe`; sie enthält auch das Kommandozeilenprogramm, `bin\openstentor.exe`. Sie nutzt wie die MSI `%APPDATA%\openstentor`, außer wenn neben `OpenStentor.exe` ein Ordner namens `OpenStentor-data` liegt: Lege einen an, damit auch sie portabel wird, und das Kommandozeilenprogramm folgt ihm.

Stille Installationen, für Skripte und für viele Rechner:

```
msiexec /i openstentor-<version>-windows-x86_64.msi /qn
msiexec /i openstentor-<version>-windows-x86_64.msi /qn DESKTOPSHORTCUT=1 STARTMENUSHORTCUT=0 ADDTOPATH=0 INSTALLFOLDER="D:\OpenStentor"
openstentor-<version>-windows-setup.exe /VERYSILENT /SUPPRESSMSGBOXES /TASKS="desktop,startmenu,path" /DIR="D:\OpenStentor"
msiexec /x openstentor-<version>-windows-x86_64.msi /qn
```

Beim Entfernen von OpenStentor werden deine Shows, deine Sounds und deine Einstellungen nie gelöscht: Sie bleiben in `%APPDATA%\openstentor`,
und der Assistent sagt das, bevor er etwas entfernt.

Die Dateien sind noch nicht signiert: Windows zeigt „Der Computer wurde durch Windows geschützt“. Wähle „Weitere Informationen“ und
dann „Trotzdem ausführen“.

**MSIX.** Die `.msixbundle` ist das Format des Microsoft Store und der Schaltfläche „Installieren“ von Windows 11. Sie wird
niemandem angeboten, bevor sie signiert ist, denn Windows lehnt ein Paket ab, das nicht oder von einem Unbekannten signiert ist.
Sobald es ein Zertifikat gibt (Secrets `MSIX_CERTIFICATE` und `MSIX_CERTIFICATE_PASSWORD`, Variablen `MSIX_IDENTITY_NAME`
und `MSIX_PUBLISHER`), wird das Bundle signiert und kommt mit einer `.appinstaller`, die die Website ausliefert; ein Doppelklick darauf
installiert das Bundle und hält es aktuell. Im Store signiert Microsoft es. Was sich gegenüber der MSI ändert:

| | MSI, Setup, Zip | MSIX |
|-|-----------------|------|
| Wo das Programm liegt | `C:\Program Files\OpenStentor` | `C:\Program Files\WindowsApps`, schreibgeschützt |
| Shows, Sounds, Bibliothek | `%APPDATA%\openstentor` | `Documents\openstentor`, damit sie beim Entfernen des Pakets erhalten bleiben |
| Einstellungen und Caches | `%APPDATA%`, `%LOCALAPPDATA%` | dieselben Ordner, aber privat für das Paket und mit ihm entfernt |
| Start bei der Anmeldung | Schlüssel `Run` der Registry | der Autostart-Task des Pakets (Einstellungen, Apps, Autostart) |
| Befehl `openstentor` | `PATH` | ein Ausführungsalias, ohne Änderung von `PATH` |

Beim ersten Start kopiert das MSIX die Shows und die Bibliothek aus `%APPDATA%\openstentor` nach `Documents\openstentor`
und lässt die Originale, wo sie waren. Beide Formate lassen sich nebeneinander installieren; behalte nur eines.

Zum Umwandeln von Sounds braucht es ffmpeg: `winget install Gyan.FFmpeg`.

## macOS

Öffne die `.dmg` und ziehe OpenStentor in den Ordner „Programme“. Die Anwendung ist noch nicht notarisiert: Beim ersten Mal
weigert sich macOS, sie zu öffnen. Gehe zu Systemeinstellungen, Datenschutz & Sicherheit und wähle „Trotzdem öffnen“.

Die Pegelanzeigen hören den USB-Ton der Konsole mit, deshalb fragt macOS nach dem Zugriff auf das Mikrofon.
Es wird nichts aufgenommen oder gesendet. Lehnst du ab, funktioniert alles außer den Pegelanzeigen. Zum Umwandeln von Sounds braucht es
ffmpeg: `brew install ffmpeg`.

## FreeBSD

Nimm das `.pkg` deiner Version, 14 oder 15: Ein Paket lässt sich nur auf der Version installieren, für die es gebaut wurde.

```
sudo pkg add ./openstentor-<version>-freebsd14-amd64.pkg
sudo pkg install libxkbcommon dejavu ffmpeg pipewire
```

Es legt die Gruppe `openstentor` an. Um eine Konsole zu erreichen, lade den Treiber, tritt der Gruppe bei und lass die Regel ihr die Konsole geben. Eine angeschlossene Konsole bekommt die Gruppe von selbst; das Skript ist für die Konsolen, die beim Start des Rechners schon da waren:

```
sudo kldload hidraw
sudo sysrc -f /boot/loader.conf hidraw_load=YES
sudo pw groupmod openstentor -m "$USER"
sudo sysrc openstentor_hidraw_enable=YES
sudo service devd restart
sudo service openstentor_hidraw start
```

Melde dich neu an, damit die Gruppe zählt. Sagt OpenStentor, dass es die Konsole nicht öffnen darf, stehen dieselben Schritte auf seiner Seite. Das Fenster braucht eine Schriftart, eine X11- oder Wayland-Sitzung und `libxkbcommon`; zum Umwandeln von Klängen braucht es ffmpeg, für die Vorschau `pw-play`. Der Pad-Speicher wird benutzt, wenn du ihn einhängst, zum Beispiel mit `sudo mount -t msdosfs /dev/da0s1 /mnt`, oder wenn dein Desktop es tut; OpenStentor hängt nie einen Datenträger ein und formatiert nie einen. In einer virtuellen Maschine ausprobiert, ohne Konsole: [platforms.md](platforms.md#freebsd).

## OpenBSD, NetBSD und DragonFly

Entpacke das Archiv im Wurzelverzeichnis, wodurch die Dateien in `/usr/local` landen: `sudo tar -xzf openstentor-<version>-openbsd-x86_64.tar.gz -C /`. Das Fenster braucht eine Schriftart, libxkbcommon und eine X11-Sitzung. Diese Systeme öffnen die Oberfläche nur mit der simulierten Konsole (`openstentor --demo`): Sie haben keinen Zugang zur Konsole, und [platforms.md](platforms.md#openbsd-netbsd-and-dragonfly) sagt, warum. In einer virtuellen Maschine ausprobiert, ohne Konsole.

## Linux

Ziel: vom Download bis zur verbundenen Konsole in zwei Minuten. Zwei Schritte:

1. das Paket installieren (kurzer Weg weiter unten);
2. die Konsole anschließen und OpenStentor starten.

Für das AppImage und das Flatpak kommt ein dritter Schritt dazu, siehe [Schutz vor dem Einfrieren](#freeze-protection).

Die Pakete liegen auf der [Seite der Releases](https://github.com/BaptGosse/OpenStentor/releases). Für Fedora, Debian, Ubuntu und Arch
gibt es auch ein [Repository](#repositories): Du fügst es einmal hinzu, und das System aktualisiert OpenStentor danach zusammen mit allem anderen.
Jede Datei steht in `SHA256SUMS` und trägt eine Herkunftsbescheinigung des Builds (Build Provenance Attestation):

```
sha256sum -c SHA256SUMS --ignore-missing
gh attestation verify <file> --repo BaptGosse/OpenStentor
```

## Repositorys

Zwei Befehle pro System, danach halten `dnf upgrade`, `apt upgrade` oder `pacman -Syu` OpenStentor aktuell. Die
Repositorys sind signiert. Der Schlüssel des Projekts hat diesen Fingerabdruck, den du vergleichen solltest, bevor du ihm vertraust:

```
81F9713FF802032E525D7450016A27829811841F
```

Das Repository teilen sich die Programme von BaptGosse: [BaptGosse/linux-packages](https://github.com/BaptGosse/linux-packages). Das Paket dieses Programms
heißt `openstentor`. Die Repository-Dateien sind klein: Adresse und Schlüssel stehen in einem Paket namens `baptgosse-release`, das
die Befehle unten zusammen mit der Anwendung installieren. So erreicht dich eine spätere Änderung von Adresse oder
Schlüssel mit einem normalen Update. Wie das gebaut und veröffentlicht wird, steht in [repositories.md](repositories.md).

**Wenn du das Repository von OpenStentor für die 0.2.0 hinzugefügt hast**, musst du nichts tun: Dein nächstes normales Update stellt
den Computer auf dieses um. `dnf` fragt noch einmal nach dem Schlüssel, es ist derselbe, weil es sich die Antwort pro Adresse merkt.
Unter Debian und Arch behält das Paket mit der Adresse seinen Namen, `openstentor-release`, ebenso der Abschnitt
`[openstentor]` in `pacman.conf`.

### Fedora, Nobara, Bazzite und andere RPM-Systeme (x86-64, ARM64)

```
sudo dnf config-manager addrepo --from-repofile=https://packages.baptgosse.eu/rpm/baptgosse.repo
sudo dnf install baptgosse-release openstentor
```

`dnf` zeigt den Schlüssel und seinen Fingerabdruck beim ersten Mal an und fragt, ob er importiert werden soll: Vergleiche ihn mit dem oben genannten.
Mit dnf 4 (Fedora 40 und älter) lautet der erste Befehl
`sudo dnf config-manager --add-repo https://packages.baptgosse.eu/rpm/baptgosse.repo`.
Auf Silverblue, Kinoite und Bazzite: `sudo curl -fsSLo /etc/yum.repos.d/baptgosse.repo https://packages.baptgosse.eu/rpm/baptgosse.repo && rpm-ostree install baptgosse-release openstentor`,
danach neu starten.

Den Schlüssel prüfen, ohne etwas zu installieren: `curl -fsSL https://packages.baptgosse.eu/rpm/baptgosse.asc | gpg --show-keys --fingerprint`.

Entfernen: `sudo dnf remove openstentor baptgosse-release`. Der Schlüssel bleibt in der RPM-Datenbank. Um ihn ebenfalls zu entfernen, suche ihn
mit `rpm -qa gpg-pubkey --qf '%{NAME}-%{VERSION}-%{RELEASE} %{SUMMARY}\n'` und gib seinen Namen an `sudo rpm -e` weiter.

### Debian, Ubuntu, Mint und Pop!_OS (amd64, arm64, armhf, riscv64, i386)

```
sudo curl -fsSL --create-dirs -o /etc/apt/keyrings/baptgosse.gpg https://packages.baptgosse.eu/deb/baptgosse.gpg -o /etc/apt/sources.list.d/baptgosse.sources https://packages.baptgosse.eu/deb/baptgosse.sources
sudo apt update && sudo apt install baptgosse-release openstentor
```

Der Schlüssel gilt nur für dieses Repository (`Signed-By` in der Datei `.sources`), nie über `apt-key`. `curl` gibt es mit
`sudo apt install curl`, falls es fehlt. Den Schlüssel prüfen: `gpg --show-keys --fingerprint /etc/apt/keyrings/baptgosse.gpg`.

Entfernen: `sudo apt purge openstentor baptgosse-release`. Wurde `baptgosse-release` nie installiert, dann zusätzlich
`sudo rm /etc/apt/sources.list.d/baptgosse.sources /etc/apt/keyrings/baptgosse.gpg`.

### Arch, Manjaro, EndeavourOS (x86-64, ARM64)

```
curl -fsSL https://packages.baptgosse.eu/arch/baptgosse.asc | sudo pacman-key --add - && sudo pacman-key --lsign-key 81F9713FF802032E525D7450016A27829811841F && sudo pacman -U https://packages.baptgosse.eu/arch/baptgosse-release.pkg.tar.zst
printf '\n[baptgosse]\nInclude = /etc/pacman.d/baptgosse-mirrorlist\n' | sudo tee -a /etc/pacman.conf >/dev/null && sudo pacman -Syu openstentor
```

Der erste Befehl vertraut nur dem Schlüssel mit dem angegebenen Fingerabdruck: Er schlägt fehl, wenn der heruntergeladene Schlüssel ein anderer ist.
Ein Paket kann `pacman.conf` nicht ändern, deshalb verweist die Datei nur auf `/etc/pacman.d/baptgosse-mirrorlist`, eine Datei,
die `baptgosse-release` besitzt und aktualisiert.

Entfernen: `sudo pacman -Rns openstentor baptgosse-release`, die beiden Zeilen `[baptgosse]` aus
`/etc/pacman.conf` löschen, dann `sudo pacman-key --delete 81F9713FF802032E525D7450016A27829811841F`.

### openSUSE Leap 16.0, Tumbleweed (x86-64, ARM64)

```
sudo zypper addrepo https://packages.baptgosse.eu/rpm-suse/baptgosse.repo
sudo zypper install baptgosse-release openstentor
```

`zypper` zeigt beim ersten Mal den Schlüssel mit seinem Fingerabdruck und fragt, ob du ihm vertraust: Vergleiche ihn mit dem oben.
Den Schlüssel prüfen, ohne etwas zu installieren: `curl -fsSL https://packages.baptgosse.eu/rpm-suse/baptgosse.asc | gpg --show-keys --fingerprint`.

Entfernen: `sudo zypper remove openstentor baptgosse-release`.

### AlmaLinux, Rocky Linux, CentOS Stream, RHEL 10 (x86-64, ARM64)

```
sudo dnf config-manager --add-repo https://packages.baptgosse.eu/rpm-el10/baptgosse.repo
sudo dnf install baptgosse-release openstentor
```

Kennt `dnf` den Befehl `config-manager` nicht, führe zuerst `sudo dnf install dnf-plugins-core` aus. Danach fragt `dnf`, ob der Schlüssel
importiert werden soll: Vergleiche seinen Fingerabdruck mit dem oben. ffmpeg, das die Klänge umwandelt, kommt aus EPEL:
`sudo dnf install epel-release` vor dem zweiten Befehl. Den Schlüssel prüfen, ohne etwas zu installieren: `curl -fsSL https://packages.baptgosse.eu/rpm-el10/baptgosse.asc | gpg --show-keys --fingerprint`.

Entfernen: `sudo dnf remove openstentor baptgosse-release`.

### Andere Distributionen

AppImage, Archive, Nix und Flatpak: siehe die nächsten Abschnitte.

## Deine Distribution

Ein Paket bedient eine ganze Familie: Ubuntu, Zorin OS und Pop!_OS nehmen dasselbe deb, AlmaLinux und Rocky Linux dasselbe rpm. Die [Download-Seite](https://openstentor.baptgosse.eu/downloads/) findet deine Distribution über ihren Namen und nennt die Datei und den Befehl ihrer Familie; diese Tabelle ist dieselbe Liste. „Basiert auf“ ist die älteste Basis, auf der sich die Datei installieren lässt: das deb braucht glibc 2.35 (Debian 12, Ubuntu 22.04), das Fedora-rpm ist auf Fedora 44 gebaut, das für RHEL auf RHEL 10, das für openSUSE auf Leap 16.0. Eine ältere Basis kann die Datei nicht installieren, und das AppImage braucht dieselbe glibc: nimm das Flatpak, mit seinen Grenzen, oder baue aus dem Quellcode.

<!-- distributions -->
| Distribution | Paket | Die Datei installieren | Basiert auf |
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

Auf Bazzite, Silverblue, Kinoite, Bluefin und Aurora legt der Befehl das Paket mit `rpm-ostree` darüber: zum Benutzen neu starten. Auf openSUSE MicroOS, Aeon und Kalpa kommt die Datei in den nächsten Snapshot, und das System muss neu starten. Auf SteamOS sind die Systemordner schreibgeschützt, und ein Update von SteamOS löscht, was dort abgelegt wurde: nimm das AppImage aus deinem Home-Ordner. Die udev-Regel und der Schutz vor dem Einfrieren brauchen das System und wurden dort nicht ausprobiert.

In einem Container ausprobiert, ohne Mischpult: openSUSE Leap und Tumbleweed (zypper), AlmaLinux, Rocky Linux und CentOS Stream (dnf), Alpine (apk), NixOS (eine virtuelle Maschine) und das Flatpak (seine eigene Sandbox). Jeder Versuch installiert die Datei, startet `openstentor --version`, öffnet jede Seite mit dem simulierten Mischpult ohne Grafikkarte, aktualisiert von der vorigen Version, wenn sie dieselbe Art Datei hat, und entfernt sie wieder. Nicht ausprobiert: RHEL selbst, postmarketOS, openSUSE MicroOS, SteamOS und die Systeme, die das Paket eines anderen nehmen.

### openSUSE (Tumbleweed, Leap, MicroOS)

Das rpm `openstentor-<version>-1.suse.<processor>.rpm` ist auf Leap 16.0 gebaut und lässt sich auch auf Tumbleweed installieren. `sudo zypper install --allow-unsigned-rpm ./<file>` installiert es mit allem, was es braucht: `pipewire-tools`, `udisks2`, `xdg-utils`, einen Dateidialog (`zenity` oder `kdialog`) und ein `ffmpeg` (das `ffmpeg-7` der Systemquellen oder das von Packman). Die Option ist nötig, weil das Paket noch nicht signiert ist. Zum Aktualisieren installierst du die nächste Datei genauso: der Wächter wird nicht neu gestartet. Entfernen: `sudo zypper remove openstentor`. Auf MicroOS: `sudo transactional-update pkg install --allow-unsigned-rpm ./<file>`, danach neu starten (nicht ausprobiert).

### RHEL 10, AlmaLinux, Rocky Linux, CentOS Stream

Das rpm `openstentor-<version>-1.el10.<processor>.rpm` ist auf AlmaLinux 10 gebaut, gegen die Bibliotheken von RHEL 10. RHEL liefert kein ffmpeg, das die Klänge umwandelt: es kommt aus EPEL (`sudo dnf install epel-release`, dann `sudo dnf install ffmpeg-free`) oder aus RPM Fusion, daher empfiehlt das Paket es nur, und ohne es funktioniert alles außer dem Umwandeln von Klängen und Aufnahmen. Installieren: `sudo dnf install ./<file>`; entfernen: `sudo dnf remove openstentor`. RHEL 9 und älter (glibc 2.34) können die Datei nicht ausführen: nimm das Flatpak oder baue aus dem Quellcode. RHEL selbst wurde nicht ausprobiert: es braucht ein Abonnement, und die Datei ist aus denselben Quellen und Bibliotheken gebaut wie die für AlmaLinux.

### Alpine und postmarketOS

Zwei apk-Pakete pro Prozessor, aus dem musl-Archiv gemacht, ohne neu zu kompilieren: `openstentor` und `openstentor-openrc`, der Dienst des Schutzes vor dem Einfrieren, der mit OpenRC installiert wird. Bis es das signierte Repository gibt: `sudo apk add --allow-untrusted ./openstentor-<version>-r0.x86_64.apk ./openstentor-openrc-<version>-r0.x86_64.apk`. Sie bringen `ffmpeg`, `pipewire-tools`, `udisks2`, `xdg-utils` und `zenity` mit. Starte den Wächter mit `sudo rc-update add openstentor-guard default && sudo rc-service openstentor-guard start`: für jedes angeschlossene Mischpult läuft ein Wächter, und wer den Dienst beendet, lässt sie laufen, bis das Mischpult abgezogen wird. Die udev-Regel gibt dem Benutzer am Bildschirm mit udev (eudev) und elogind Zugriff auf das Mischpult; mit mdev allein kann nur root es öffnen. Entfernen: `sudo apk del openstentor-openrc openstentor`. postmarketOS nimmt dieselben Pakete; nicht ausprobiert, der Versuch läuft in Alpine.

### Void, Gentoo, Slackware, Snap

**Void Linux.** `openstentor-<version>_1.<processor>.xbps` (`x86_64` oder `aarch64`, und `-musl` für die musl-Variante), aus dem Archiv derselben libc gemacht: `xbps-rindex -a ./openstentor-<version>_1.x86_64.xbps && sudo xbps-install --repository=. openstentor`. Es bringt `ffmpeg`, `pipewire`, `udisks2`, `xdg-utils` und `zenity` mit und einen runit-Dienst für den Wächter: `sudo ln -s /etc/sv/openstentor-guard /var/service/`. `packaging/linux/void/srcpkgs/openstentor/template` ist die Vorlage für void-packages, noch nicht gebaut. Die xbps-Pakete wurden in einem Container ausprobiert, ohne Mischpult.

**Gentoo.** Das Overlay ist der Ordner `packaging/gentoo`: `media-sound/openstentor` baut aus dem Quellcode mit den mitgelieferten Crates (Rust 1.92), `media-sound/openstentor-bin` nimmt das Archiv der Version. Lege den Ordner dorthin, wo Portage ein Overlay liest, erzeuge das `Manifest` mit `pkgdev manifest`, sobald die Version veröffentlicht ist, und dann `sudo emerge media-sound/openstentor-bin`. Mit OpenRC startest du den Wächter mit `rc-update add openstentor-guard default`. Nicht ausprobiert: es braucht den Portage-Baum.

**Slackware.** `openstentor-<version>-x86_64-1_bg.txz`, von `packaging/slackware/openstentor.SlackBuild` aus dem glibc-Archiv gemacht. Es ist für Slackware -current: das Programm braucht glibc 2.35, Slackware 15.0 hat 2.33. `sudo upgradepkg --install-new ./<file>`, dann `/etc/rc.d/rc.openstentor-guard` aus `rc.local` starten. Ausprobiert wurden nur Installation, Aktualisierung und Entfernen, in einem Basis-Image ohne Desktop, und das Programm wurde dort nicht gestartet.

**Snap.** `snap/snapcraft.yaml` baut `openstentor_<version>_<arch>.snap`: `sudo snap install --dangerous ./<file>`, dann von Hand `sudo snap connect openstentor:raw-usb`, sonst bleibt das Mischpult unerreichbar. Der Wächter und der Speicher des Mischpults funktionieren in einem Snap nicht. Die Veröffentlichung im Snap Store braucht ein Konto und bleibt dem Maintainer überlassen.

**GNU Guix und Solus** haben kein Paket: beide bauen aus dem Quellcode in ihrem eigenen Repository, mit ihrem eigenen Rust, und das AppImage, das Flatpak und das Archiv laufen dort schon.

## Kurzer Weg pro Distribution

Die Tabelle installiert eine Datei, die du heruntergeladen hast. Sie aktualisiert sich nicht selbst. Nimm lieber die Repositorys von oben, wenn dein System eines hat.

| Distribution | Befehl |
|--------------|--------|
| Fedora, Nobara und Bazzite (RPM) | `sudo dnf install ./openstentor-<version>-1.fc44.x86_64.rpm` |
| Fedora Silverblue, Kinoite, Bazzite | `rpm-ostree install ./openstentor-<version>-1.fc44.x86_64.rpm`, danach neu starten |
| openSUSE Tumbleweed, Leap | `sudo zypper install --allow-unsigned-rpm ./openstentor-<version>-1.suse.x86_64.rpm` |
| AlmaLinux, Rocky Linux, RHEL, CentOS Stream 10 | `sudo dnf install ./openstentor-<version>-1.el10.x86_64.rpm` |
| Debian, Ubuntu, Mint, Pop!_OS | `sudo apt install ./openstentor_<version>_amd64.deb` (`arm64` auf ARM) |
| Arch, Manjaro, EndeavourOS | `sudo pacman -U ./openstentor-<version>-1-x86_64.pkg.tar.zst` (`aarch64` auf ARM) |
| NixOS | siehe [Nix](#nix) |
| Jede andere Distribution | AppImage: `chmod +x OpenStentor-<version>-x86_64.AppImage && ./OpenStentor-<version>-x86_64.AppImage` |
| Alpine, postmarketOS | `sudo apk add --allow-untrusted ./openstentor-<version>-r0.x86_64.apk ./openstentor-openrc-<version>-r0.x86_64.apk` |
| Unveränderlich oder nur Sandbox | Flatpak, mit Einschränkungen: siehe [Flatpak](#flatpak) |

RPM und deb ziehen ihre Laufzeitwerkzeuge von selbst nach. Beim AppImage, beim Flatpak und bei Nix
(außerhalb von NixOS) müssen die unten aufgeführten Werkzeuge auf dem Rechner vorhanden sein.

Die Anwendung spricht neun Sprachen. Chinesisch braucht auf dem System eine Schrift mit den Han-Zeichen: Die meisten Desktops haben schon eine, und die Pakete schlagen sie nur vor. Ohne eine solche Schrift können die chinesischen Zeichen als leere Kästchen erscheinen: Installiere eine, zum Beispiel Noto Sans CJK.

## Von einer Version mit dem früheren Namen

Die Anwendung hieß OpenCaster, bevor es ihre erste öffentliche Version gab. <!-- FORMER name -->

1. Installiere OpenStentor. Seine RPM-, deb- und Arch-Pakete entfernen ein Paket mit dem früheren Namen von selbst. Unter
   Windows ersetzt die neue `.msi` die alte. Unter macOS wirfst du die alte Anwendung in den Papierkorb.
2. Wurde die alte Version von Hand installiert, führe `packaging/linux/remove-former.sh` aus dem Quellbaum aus, einmal
   mit `sudo` für die Dateien des ganzen Systems und einmal ohne für die in deinem Home-Ordner. Das Skript zeigt die
   Liste und fragt nach. Beide Versionen dürfen währenddessen installiert sein: Zwei Wächter, die dieselbe Konsole lesen, schaden nicht.
3. Zieh die Konsole ab und steck sie wieder an, wenn du sie gerade nicht brauchst: Damit endet der alte Wächter. Halte ihn nicht an,
   solange die Konsole angeschlossen ist.

Beim ersten Start kopiert OpenStentor die Shows, Einstellungen und den Zustand der alten Version und lässt die Originale
an ihrem Platz. Es öffnet Shows, Boards und Stimmvorgaben (Voice Presets), die damit gespeichert wurden. Ein Kernel-Parameter, den der alte Helfer gesetzt hat,
wirkt weiter: `openstentor-protect` erkennt ihn. Zwei Dinge werden nicht übernommen: „Bei der Anmeldung starten“, das du in den Einstellungen
wieder einschalten musst, und die Mikrofonquellen, die auf der Seite Computer angelegt wurden. Sie funktionieren weiter, werden aber nicht mehr
aufgelistet (Dateien `60-*.conf` in `~/.config/pipewire/pipewire.conf.d`, von Hand zu löschen).

## Laufzeitwerkzeuge

OpenStentor ruft diese Programme auf. Die nativen Pakete hängen von ihnen ab.

| Werkzeug | Paket (Fedora / Debian / Arch) | Wofür |
|----------|--------------------------------|-------|
| `ffmpeg` | ffmpeg-free oder ffmpeg / ffmpeg / ffmpeg | Aufnahmen und Pad-Sounds umwandeln |
| `pw-dump`, `pw-record`, `pw-play` | pipewire-utils / pipewire-bin / pipewire | Audiogeräte und Pegelanzeigen der Konsole |
| `udisksctl` | udisks2 / udisks2 / udisks2 | den Speicher der Konsole einhängen |
| `zenity` oder `kdialog` | zenity oder kdialog | Dateidialoge |
| `xdg-open` | xdg-utils | Links und Ordner öffnen |

## Zugriff auf die Konsole (udev)

Die Pakete installieren `70-openstentor.rules`. Die Regel versieht den `hidraw`-Knoten der Konsole mit `uaccess`, damit
der angemeldete Benutzer ihn ohne Root-Rechte öffnen kann. Das Paket wendet sie sofort an, auch auf eine Konsole,
die schon angeschlossen ist. Beim AppImage und beim Flatpak installierst du sie einmal von Hand:

```
sudo install -Dm644 70-openstentor.rules /etc/udev/rules.d/70-openstentor.rules
sudo udevadm control --reload-rules
```

(Die Datei liegt in `packaging/linux/` des Quellcodes und im Flatpak unter `share/openstentor/udev/`.)

## Schutz vor dem Einfrieren

Sobald ein Programm mit der Konsole gesprochen hat, meldet die Konsole dem Computer jede Änderung und wartet,
bis die Meldung gelesen wurde. Liest nichts mehr ihre Steuerschnittstelle aus, wartet sie endlos: Fader und
Tasten reagieren nicht mehr, bis sie neu gestartet wird. Etwas muss weiterlesen.

### Der Wächter

Die Pakete installieren ihn, und es ist nichts einzurichten: kein Befehl, kein Neustart, kein Boot-Parameter.

1. `openstentor-guard` ist ein kleines Programm, das nur eines tut: Es liest die Steuerschnittstelle einer
   Konsole und wirft alles weg. Es schreibt nie darauf.
2. Eine udev-Regel startet es als Dienst, sobald eine RØDE-Konsole angeschlossen wird, gleich welches Modell und welcher USB-
   Modus: `openstentor-guard@hidraw12.service`, einer pro Konsole.
3. Linux gibt jedem Programm seine eigene Kopie dessen, was die Konsole sendet, der Wächter nimmt also nichts von
   OpenStentor weg. Zwischen zwei Meldungen schläft er, ohne Timer.
4. Er läuft ohne jede Befugnis von Root: kein Netzwerk, ein Gerät, nur lesend.
5. Bevor OpenStentor eine Konsole öffnet, prüft es, ob ein Wächter genau diese Konsole abhört oder ob es der
   Kernel tut (siehe unten). Andernfalls öffnet es sie nicht und sagt, was zu tun ist.
6. Der Wächter endet, wenn die Konsole abgezogen wird, und nie vorher: Ein Update startet ihn nicht neu, und
   das Entfernen des Pakets hält ihn nicht an.

Worauf er sich stützt, Augenblick für Augenblick: [docs/architecture/freeze-guard.md](architecture/freeze-guard.md).

Zum Prüfen:

```
openstentor info                                  # Protection:  active (the guard is listening to the console)
systemctl list-units 'openstentor-guard@*'        # eine Zeile pro Konsole, active (running)
```

Zum Entfernen entfernst du das Paket und ziehst die Konsole einmal ab. Um das Paket ohne den Wächter zu behalten:
`sudo systemctl mask openstentor-guard@.service`, dann die Konsole abziehen und wieder anstecken. Halte den
Dienst nicht an, solange die Konsole angeschlossen ist: Hat ein Programm mit der Konsole gesprochen, friert sie bei der
nächsten Änderung ein.

| Installiert über | Wächter |
|------------------|---------|
| rpm, deb, Arch | ja, auch für eine Konsole, die schon angeschlossen ist |
| NixOS-Modul | ja (`freezeProtection`) |
| Archiv `openstentor-<version>-linux-<arch>.tar.gz` | `sudo tar -xzf openstentor-*-linux-*.tar.gz -C /`, dann `sudo /usr/libexec/openstentor/openstentor-guard-reload` |
| Quellcode | `just install`, zum Entfernen `just uninstall` |
| apk (Alpine, postmarketOS) | mit OpenRC: `rc-update add openstentor-guard default` (siehe oben) |
| AppImage, Flatpak | nein: Sie können keinen Dienst installieren. Installiere das Archiv von oben daneben oder setze den Kernel-Parameter |

### Ohne systemd

udev kann kein dauerhaft laufendes Programm starten, deshalb muss dein Dienstmanager den Wächter starten. Am einfachsten ist
der Kernel-Parameter weiter unten. Oder du nimmst den Wächter aus dem Archiv und führst dieses Skript als Dienst aus, der
neu gestartet wird, wenn er endet, zum Beispiel als `/etc/sv/openstentor-guard/run` mit runit oder mit
`supervisor=supervise-daemon` und `respawn_delay=2` bei OpenRC:

```sh
#!/bin/sh
# Bewacht die erste gefundene RØDE-Konsole.
for uevent in /sys/class/hidraw/hidraw*/device/uevent; do
    grep -qs '^HID_ID=0003:000019F7:' "$uevent" || continue
    node=${uevent#/sys/class/hidraw/}
    exec /usr/libexec/openstentor/openstentor-guard "/dev/${node%%/*}"
done
sleep 2
```

OpenStentor erkennt diesen Wächter wie den anderen. Auf diesen Systemen hat es noch niemand ausprobiert.

### Kernel-Parameter

Der Kernel kann die Konsole selbst auslesen. Dafür braucht es einen Boot-Parameter und einen Neustart. Für einen Pro II:

```
usbhid.quirks=0x19f7:0x0094:0x00000400,0x19f7:0x0037:0x00000400,0x19f7:0x0092:0x00000400,0x19f7:0x0078:0x00000400
```

für einen Duo:

```
usbhid.quirks=0x19f7:0x0095:0x00000400,0x19f7:0x0050:0x00000400,0x19f7:0x0093:0x00000400,0x19f7:0x0079:0x00000400
```

und für beide an einem Computer, die sich die Plätze teilen, je zwei USB-Modi:

```
usbhid.quirks=0x19f7:0x0094:0x00000400,0x19f7:0x0095:0x00000400,0x19f7:0x0037:0x00000400,0x19f7:0x0050:0x00000400
```

Der Parameter ersetzt beim Setzen alles Bisherige: Nimm nie die Zeile eines Modells an einem Computer, der beide hat. Der
Wächter deckt jeden Modus jeder Konsole ab.

Der Kernel nimmt **insgesamt vier Einträge**, alle Geräte zusammen. Den Rest ignoriert er, und wo `usbhid` ein
Modul ist (Debian, Ubuntu), verhindert eine längere Liste, dass der Treiber startet: USB-Tastaturen und -Mäuse funktionieren dann
nicht mehr, mit oder ohne Wächter. Frühere Versionen dieser Seite nannten sieben bis vierzehn Einträge: Hast du sie
kopiert, führe vor dem Neustart den Helfer unten aus. OpenStentor warnt vor einer solchen Liste. Ein zweites `usbhid.quirks` überschreibt das erste: Behalte nur eines.

Die vier IDs sind die normalen USB-Modi des Modells. Der zweite USB-Anschluss, der keine Befehle annimmt, und der
Modus eines Firmware-Updates fehlen.

**Kein Paket ändert Boot-Parameter.** Das machst du selbst, bei angeschlossener Konsole und mit einem Helfer, der zuerst
seinen Plan zeigt:

```
sudo /usr/libexec/openstentor/openstentor-protect            # den Plan zeigen, nichts ändern
sudo /usr/libexec/openstentor/openstentor-protect apply      # den Plan zeigen, nachfragen, anwenden
sudo /usr/libexec/openstentor/openstentor-protect undo       # nur unsere Einträge entfernen
```

Er behält die Einträge deiner anderen Geräte und gibt der Konsole die übrigen Plätze, ihre aktuelle USB-ID
zuerst. Ein Pro II und ein Duo teilen sie sich, auch wenn eines davon abgezogen ist. Bei vier anderen Einträgen ist für die Konsole kein Platz, und er sagt es: Nimm dann den Wächter.

Er erkennt rpm-ostree, grubby, GRUB (`/etc/default/grub`) und systemd-boot (`/etc/kernel/cmdline`),
tut nichts, wenn der Parameter schon gesetzt ist, löscht nie eine Datei (geänderte Dateien bekommen eine Kopie `.openstentor.bak`)
und fragt vor jeder Aktion nach (`--yes` überspringt die Frage, `--method` erzwingt eine Erkennung, `--console
pro-ii` oder `--console duo`, wenn die Konsole nicht angeschlossen ist). Starte danach neu: Der Kernel liest den
Parameter nur beim Start, und vorher wirkt nichts. `openstentor info` zeigt, ob der
Schutz aktiv ist, und warnt, wenn der nächste Neustart ihn verlieren würde. Das Skript liegt auch im Quellbaum
(`packaging/linux/openstentor-protect`), für das AppImage, das Flatpak und manuelle Installationen.

Parameter und Wächter lassen sich zusammen verwenden. Hast du den Wächter, kannst du den Parameter mit
`undo` entfernen.

## Nix

```
nix run github:BaptGosse/OpenStentor          # ausprobieren
nix develop github:BaptGosse/OpenStentor      # Entwicklungsumgebung
```

Unter NixOS fügst du den Flake als Eingabe hinzu und aktivierst das Modul. Es installiert das Paket, die udev-Regeln und
den Wächter gegen das Einfrieren (abschaltbar mit `freezeProtection = false`). `kernelParameter = true` fügt den Kernel-
Parameter hinzu, für einen Pro II, für einen Duo mit `console = "duo"` oder für beide mit `console = "both"`. Einträge anderer Geräte gehören dann in
`otherQuirks`, nicht in ein zweites `usbhid.quirks`:

```nix
{
  imports = [ openstentor.nixosModules.default ];
  programs.openstentor.enable = true;
}
```

Der Flake ist gesperrt: `flake.lock` legt die Version von nixpkgs fest. Der Workflow Builds baut ihn auf x86-64 und ARM64, startet ihn, öffnet jede Seite, installiert und entfernt ihn über ein Profil und startet eine virtuelle NixOS-Maschine mit eingeschaltetem Modul, in der das Programm, die udev-Regel und die Unit des Wächters gesucht werden.

## Flatpak

Das Bundle `OpenStentor-<version>-<processor>.flatpak` liegt in jeder Version: `flatpak install --user ./OpenStentor-<version>-x86_64.flatpak` (die Runtime kommt von Flathub). Es wird offline aus `Cargo.lock` gebaut, mit dem Manifest `packaging/linux/flatpak/io.github.baptgosse.OpenStentor.yml`. Es bei Flathub einzureichen bleibt dem Maintainer überlassen: `packaging/linux/flatpak/flathub-manifest.sh` erzeugt das Manifest mit dem Quellarchiv der Version und die Liste der Crates, die man dort abgibt.

Was die Sandbox bekommt, und sonst nichts: `--device=all` (der einzige Weg zu `/dev/hidraw*`, und es legt alle Geräte offen), das Fenster (Wayland oder X11 und die Grafikkarte), den PipeWire-Socket, schreibgeschützte Ansichten von `/run/openstentor-guard` und `/sys/module/usbhid` sowie die Dienste für Benachrichtigungen und Tray. Sie hat keinen Zugriff auf deine Dateien, auf USB-Datenträger oder auf den Systembus: `flatpak override --user --filesystem=<folder>` gibt ihr einen Ordner.

Was darin nicht funktioniert: die Sandbox kann weder die udev-Regel noch den Schutz vor dem Einfrieren installieren (beides auf dem Host einrichten, siehe oben, dann das Flatpak neu starten), und die Runtime hat weder `pw-dump`, `pw-record`, `pw-play`, `udisksctl`, `ffmpeg`, `zenity` noch `kdialog`. Die Audiogeräte des Mischpults, Aufnehmen und Abspielen, die Übertragungen von der SD-Karte und vom Pad-Speicher, das Umwandeln von Klängen und die Dateidialoge sind nicht verfügbar. Nimm lieber ein natives Paket oder das AppImage, wenn du kannst. Das Bundle wurde in einer Flatpak-Sandbox ausprobiert, ohne Mischpult.

## Aus dem Quellcode kompilieren

Rust 1.92 oder neuer sowie die Entwicklungsdateien von fontconfig und xkbcommon:

```
cargo build --release --locked -p openstentor -p openstentor-device
packaging/linux/stage.sh target/release/openstentor "$PWD/stage" /usr   # optional, legt die Dateien aus
```

Das Release-Profil nutzt Fat LTO, eine Codegen-Unit und entfernte Symbole: Das Linken
dauert einige Minuten bis eine halbe Stunde und braucht etwa 7 GB freien Arbeitsspeicher. Für schnelle lokale Builds nimm
`cargo build -p openstentor`.

## Aktualisieren

Ein Paket aus einem unserer Repositorys wird mit dem System aktualisiert. Mit Nix aktualisierst du den Flake (`nix flake update`) und baust neu. Eine Datei, die du von Hand installiert hast (rpm, deb, Flatpak, AppImage, Archiv, Installer für Windows oder macOS), nicht: Installiere die nächste Version darüber. Deine Shows und Einstellungen bleiben.

OpenStentor kann dir sagen, dass eine neue Version erschienen ist. Unter Einstellungen, Info fragt **Nach einer neuen Version suchen** einmal nach und nennt das Ergebnis in einem Satz: Du hast die neueste Version, eine Version ist erschienen, oder warum die Suche nicht möglich war. **Einmal am Tag nachsehen** ist aus, bis du es einschaltest. Eine Suche ist eine gewöhnliche Anfrage an `openstentor.baptgosse.eu` nach einer Datei von wenigen Bytes, die das neueste Release nennt (`https://openstentor.baptgosse.eu/version.json`). Sie trägt den Namen `OpenStentor` und sonst nichts: keine Version, kein System, keine Kennung. Nichts wird heruntergeladen oder installiert.

Bei eingeschaltetem Schalter sucht die Anwendung höchstens einmal am Tag, eine Minute oder mehr nach dem Start, nie während einer Aufnahme, und meldet sich nur bei einer neuen Version: eine ruhige Zeile, einmal pro Version, die „Nicht jetzt“ ausblendet. Kommt OpenStentor aus einem unserer Repositorys (dnf, zypper, apt oder pacman), sagt die Zeile, dass die Paketverwaltung die neue Version liefert; sonst, auch bei Nix, öffnet sie die Download-Seite. Ohne Fenster gibt `openstentor check-update` (oder `openstentor --check-update`) das Ergebnis aus und endet mit 0, ob es etwas Neues gibt oder nicht, und nur mit einem Fehler, wenn die Suche nicht möglich war. Das Flatpak hat keinen Netzzugriff und kann deshalb nicht suchen: Die neueste Version steht auf der Download-Seite.

## Deinstallieren

Nutze deine Paketverwaltung (`dnf remove openstentor`, `apt remove openstentor`, `pacman -R openstentor`, `zypper remove openstentor`, `apk del openstentor-openrc openstentor`, unter FreeBSD `pkg delete openstentor`). Die Archive der anderen BSD haben kein Deinstallationsprogramm: Lösche die Dateien, die `tar -tzf` auflistet.
Der Wächter einer angeschlossenen Konsole läuft weiter, bis du sie abziehst, damit die Konsole nicht
einfriert. Hast du den Kernel-Parameter gesetzt, führe vor dem Entfernen des Pakets `openstentor-protect undo` aus, oder
danach aus dem Quellbaum. Einstellungen und Shows bleiben in `~/.config/openstentor` und
`~/.local/share/openstentor`. Entferne sie von Hand, wenn du möchtest.
