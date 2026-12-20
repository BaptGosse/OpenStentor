# Systeme und Prozessoren

Dieselbe Anwendung und dieselben Seiten überall. Was sich unterscheidet, liegt daran, was jedes System einem
Programm erlaubt, und steht hier.

Der Workflow `Builds` kompiliert und paketiert jede Zeile der ersten Tabelle. Kompilieren beweist nichts
über die Konsole: Bisher wurde nur Linux auf x86-64 mit einer echten Konsole ausprobiert. Alles andere wartet
auf die Prüfungen aus [tests/15-platforms.md](tests/15-platforms.md).

## Ziele

| System | Prozessor | Rust-Target | Wie es gebaut wird |
|--------|-----------|-------------|--------------------|
| Linux, glibc 2.35 | x86-64 | `x86_64-unknown-linux-gnu` | nativ unter Ubuntu 22.04 |
| Linux, glibc 2.35 | ARM64 | `aarch64-unknown-linux-gnu` | nativ unter Ubuntu 22.04 für ARM |
| Linux, glibc 2.35 | ARMv7, Hardware-Gleitkomma | `armv7-unknown-linux-gnueabihf` | cross-kompiliert, unter QEMU gestartet |
| Linux, glibc 2.35 | RISC-V 64 | `riscv64gc-unknown-linux-gnu` | cross-kompiliert, unter QEMU gestartet |
| Linux, glibc 2.35 | 32-Bit-x86 mit SSE2 | `i686-unknown-linux-gnu` | cross-kompiliert, auf dem Build-Rechner gestartet |
| Linux, musl | x86-64 und ARM64 | die von Alpine | nativ in Alpine 3.24 |
| Linux, openSUSE Leap 16.0 und Tumbleweed | x86-64 und ARM64 | `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu` | rpm in einem Leap-16.0-Container gebaut, in Leap- und Tumbleweed-Containern ausprobiert, ohne Mischpult |
| Linux, RHEL 10 und Familie | x86-64 und ARM64 | `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu` | rpm in einem AlmaLinux-10-Container gebaut, in AlmaLinux-, Rocky-Linux- und CentOS-Stream-Containern ausprobiert, ohne Mischpult |
| Linux, Alpine 3.24 (apk) | x86-64 und ARM64 | die von Alpine | apk aus der musl-Version gemacht, in einem Alpine-Container ausprobiert, ohne Mischpult |
| NixOS, Nix | x86-64 und ARM64 | `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu` | von Nix aus `flake.nix` gebaut, auf einem Nix-Rechner und in einer virtuellen NixOS-Maschine ausprobiert, ohne Mischpult |
| Flatpak | x86-64 und ARM64 | `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu` | in der Flatpak-Sandbox aus `Cargo.lock` gebaut, in dieser Sandbox ausprobiert, ohne Mischpult |
| Linux, Void (xbps) | x86-64 und ARM64 | `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu` | xbps aus den glibc- und musl-Archiven gemacht, in Void-Containern ausprobiert, ohne Mischpult |
| Linux, Slackware -current | x86-64 | `x86_64-unknown-linux-gnu` | SlackBuild, der das glibc-Archiv neu verpackt (Slackware -current), nur installiert, aktualisiert und entfernt in einem Container |
| Linux, Gentoo | x86-64 und ARM64 | `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu` | Overlay mit einem Quell- und einem Binär-Ebuild, nicht ausprobiert |
| Snap | x86-64 und ARM64 | `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu` | snapcraft-Rezept, auf GitHub gebaut, auf dem Runner installiert und gestartet, ohne Mischpult |
| Windows 10 und 11 | x86-64 | `x86_64-pc-windows-msvc` | auf Windows Server 2025 |
| Windows 11 | ARM64 | `aarch64-pc-windows-msvc` | cross-kompiliert auf Windows Server 2025 |
| Windows 10 | 32-Bit-x86 | `i686-pc-windows-msvc` | cross-kompiliert auf Windows Server 2025 |
| macOS 12 und neuer | Apple Silicon und Intel | beide in einer Anwendung | auf macOS 15 |
| FreeBSD 14 und 15 | x86-64 | `x86_64-unknown-freebsd` | in einer virtuellen Maschine jeder Version, als `.pkg` |
| FreeBSD 14 | ARM64 | `aarch64-unknown-freebsd` | auf Linux cross-kompiliert, in einer virtuellen ARM64-Maschine installiert |
| OpenBSD 8.0, NetBSD 11.1, DragonFly 6.4 | x86-64 | `x86_64-unknown-openbsd`, `-netbsd`, `-dragonfly` | in einer virtuellen Maschine, als Archiv; ein Fehlschlag dort hält nichts anderes auf |
| Linux | POWER, IBM Z (Big-Endian) | `powerpc64le-`, `s390x-unknown-linux-gnu` | nur vom Compiler geprüft, kein Paket |

Kein Code hängt von SSE, NEON oder der Byte-Reihenfolge im Speicher ab. 32-Bit-Prozessoren brauchen atomare
64-Bit-Befehle, die ARMv7 und jeder x86 seit dem Pentium haben. ARMv6 (Raspberry Pi 1 und Zero) wird
nicht unterstützt.

## Was wo funktioniert

„Geschrieben“ heißt: Der Code existiert und lässt sich kompilieren, wurde aber nie mit einer Konsole ausprobiert.

|   | Linux | Windows | macOS | BSD |
|-|-------|---------|-------|-----|
| Konsole: Fader, Pads, Einstellungen, Shows | funktioniert | geschrieben | geschrieben | FreeBSD: geschrieben. Die anderen: kein Zugang zur Konsole, die Demo funktioniert |
| Anstecken und Abziehen | meldet das System | wird jede Sekunde abgefragt | wird jede Sekunde abgefragt | FreeBSD: alle zwei Sekunden gesucht. Die anderen: nein |
| Schutz vor dem Einfrieren | Wächter oder Kernel, vor dem Öffnen geprüft | siehe [unten](#freeze-protection) | siehe unten | FreeBSD: siehe unten. Die anderen: keine Konsole |
| Mehrere Konsolen | ja | ja, Speicher wird abgelehnt, solange zwei angeschlossen sind | wie Windows | FreeBSD: ja, Speicher abgelehnt, solange zwei angeschlossen sind. Die anderen: nein |
| Pad-Speicher und SD-Karte | udisks | geschrieben | geschrieben | FreeBSD: der Pad-Speicher, wenn er eingehängt ist, nicht die Karte. Die anderen: nein |
| Pegelanzeigen | PipeWire | WASAPI, geschrieben | Core Audio, geschrieben | nein |
| Den Ton der Konsole am Computer aufnehmen | PipeWire | nein | nein | nein |
| Aufnahmen abspielen | `pw-play` | die Anwendung selbst | die Anwendung selbst | `pw-play`, wenn installiert |
| Vorhören | `pw-play` | die Anwendung selbst | `afplay` | `pw-play`, wenn installiert |
| Anwendungen zwischen Konsolenkanälen verschieben | ja | nur in den Windows-Einstellungen | von macOS nicht angeboten | nein |
| Kombinierte Quellen | ja | nein | nein | nein |
| MIDI-Bindungen | ALSA | WinMM, geschrieben | Core MIDI, geschrieben | nein |
| Automatisierungs-Socket, einzelne Instanz | Unix-Socket | Named Pipe | Unix-Socket | Unix-Socket |
| WebSocket und OSC | ja | ja | ja | ja |
| Dateidialog | zenity oder kdialog | Windows | macOS | zenity oder kdialog |
| Papierkorb | freedesktop | Papierkorb | Papierkorb | freedesktop |
| Beim Anmelden starten | Desktop-Eintrag | Registry-Schlüssel `Run` | Launch Agent | Desktop-Eintrag |
| Symbol im Benachrichtigungsbereich, um ohne Fenster geöffnet zu bleiben | ja | nein | nein | nein |
| Desktop-Benachrichtigungen | der Dienst des Desktops | ein von PowerShell erzeugter Toast, ohne Schaltfläche | `osascript`, ohne Schaltfläche | der Dienst des Desktops |
| Globale Tastenkürzel | das GlobalShortcuts-Portal, wo der Desktop es hat | keine: die Seite nennt den Befehl zum Binden | keine: die Seite nennt den Befehl zum Binden | das GlobalShortcuts-Portal, wo der Desktop es hat |
| Von einem Pad gespielte Sounds | `pw-play`, auf dem gewohnten Ausgang oder einem Kanal der Konsole | die Anwendung selbst | `afplay` | `pw-play`, wenn installiert |
| Von einem Pad gedrückte Tastenkürzel | das RemoteDesktop-Portal, wo der Desktop es hat | keine: die Seite sagt es | keine: die Seite sagt es | das RemoteDesktop-Portal, wo der Desktop es hat |
| Umwandlung von Sounds | ffmpeg | ffmpeg | ffmpeg | ffmpeg |

## Schutz vor dem Einfrieren

Sobald eine Sitzung offen ist, sendet die Konsole ihre Aktualisierungen und wartet darauf, dass der Computer sie abholt. Liest
nichts mehr, reagieren ihre Fader und Tasten nicht mehr, bis sie neu gestartet wird.

Unter Linux wurde das beobachtet. Ein kleiner Wächter, den die Pakete installieren, liest weiter, oder der Kernel selbst mit
einem Boot-Parameter. OpenStentor prüft für jede Konsole, dass einer von beiden das tut, bevor es sie öffnet
([install.md](install.md#freeze-protection)).

Unter Windows und macOS:

- bekannt: Die offizielle Anwendung läuft dort und lässt sich schließen, und keines der beiden Systeme hat eine Einstellung wie
  die von Linux;
- nicht bekannt: ob das System eine herstellerdefinierte Schnittstelle weiter ausliest, die kein Programm geöffnet hat.
  Weder Microsoft noch Apple dokumentiert es, und es wurde nicht ausprobiert;
- was OpenStentor tut: Die erste Verbindung startet einen Leser, der bleibt, bis die Konsole abgezogen wird
  oder OpenStentor beendet wird. Erneutes Verbinden, das Senden von Sounds oder der Wechsel der Show lässt die Konsole nie ohne
  Leser. Das Beenden schon, genau wie das Beenden der offiziellen Anwendung.

Die Prüfung E15-30 klärt die Frage. Friert die Konsole ein, nachdem OpenStentor beendet wurde, hilft nur, OpenStentor
laufen zu lassen.

Unter FreeBSD liest `hidraw(4)` die Interrupt-Pipe nur, solange sein Knoten offen ist, und ein zweites Öffnen wird abgelehnt (`EBUSY`). Ob die Konsole dort einfriert, wenn nichts mehr liest, wurde nicht beobachtet. OpenStentor macht es wie unter Windows und macOS: Die erste Verbindung startet einen Leser, der bleibt, bis die Konsole abgezogen wird oder OpenStentor beendet wird, sodass inzwischen kein anderes Programm den Knoten öffnen kann. Die Prüfung E15-72 klärt die Frage.

## Speicher der Konsole

Die Konsole stellt ihren Pad-Speicher und ihre SD-Karte als USB-Laufwerke zur Verfügung. OpenStentor erkennt sie an ihrer
Identität und ihren Ordnern und rührt nie ein anderes Laufwerk an.

- Linux: `lsblk` und `udisksctl`.
- Windows: Das Laufwerk wird über WMI gefunden. Es wird dann mit den dokumentierten Volume-Funktionen
  gesperrt und ausgehängt, die fehlschlagen, solange ein Programm noch eine Datei geöffnet hat. OpenStentor nutzt nicht „Auswerfen“: Der
  Speicher gehört zum selben USB-Gerät wie die Steuerschnittstelle und die Soundkarte, und Windows
  würde alles zusammen abschalten. Das läuft über Windows PowerShell; ein Computer, dessen Richtlinie
  `Add-Type` verbietet (eingeschränkter Sprachmodus, Windows im S-Modus), kann keine Übertragungen nutzen.
- FreeBSD: `geom disk list` und `mount -p`; siehe [BSD](#bsd).
- macOS: `diskutil` und `system_profiler` für die USB-Identität jedes Laufwerks. Sagt er nichts, wird die SD-Karte
  nur an ihrem Namen und Ordner erkannt.

Die Konsole nimmt ihren Speicher nie zurück, solange dieser Computer ihn noch nutzt: OpenStentor hängt ihn zuerst aus,
auch wenn ihn ein früherer Lauf oder das System eingehängt hat, und fragt nach, wenn es das nicht kann. macOS hängt die SD-Karte
zum Schreiben ein; OpenStentor hängt sie vor dem Lesen erneut schreibgeschützt ein. Unter Windows geht das nicht: Dort bleibt die Karte
während eines Kopiervorgangs für die anderen Programme beschreibbar, und OpenStentor liest sie nur.

Sind zwei Konsolen angeschlossen, verweigern Windows und macOS jeden Speicherzugriff, bis er dort ausprobiert wurde: siehe
[architecture/consoles.md](architecture/consoles.md#what-each-system-provides).

### Die SD-Karte auswerfen

Wird die Karte dem Computer geliehen und läuft keine Kopie, bietet die Seite Aufnahmen „Karte auswerfen“. Nur die SD-Karte lässt sich auswerfen, nie der Pad-Speicher. Linux: `udisksctl unmount`, dann `udisksctl power-off`; antwortet das System „belegt“, nennt OpenStentor die Programme mit einer Datei auf der Karte. macOS: `diskutil eject`. Windows: das Shell-Verb „Auswerfen“, dann zehn Sekunden Wartezeit. Danach geht die Karte an die Konsole zurück, und auf die Karte wird nie geschrieben.

### Zustand der Karte

Die Zeile über den Aufnahmen sagt, wie viel Platz frei ist und, wenn der Computer die Karte hat, was er ohne Schreiben lesen kann: das Dateisystem, die Größe der Partition, den Schreibschutz und die Kennzeichen „nicht ordnungsgemäß geschlossen“ und „Fehler“ des Bootsektors. Der Bootsektor wird nur gelesen, wenn das System dem Benutzer den Zugriff auf die Platte erlaubt und kein Programm die Karte zum Schreiben eingehängt hat; sonst stützt sich die Zeile auf das, was die Konsole meldet. Die Größen werden mit 15 % Toleranz verglichen.

## Pegelanzeigen

Unter Linux liefert die Soundkarte die USB-Produkt-ID und die Kanalbelegung. Windows und macOS liefern nur einen
Namen, deshalb wird die Konsole an `RODECaster` darin erkannt, das Chat-Gerät ausgenommen. Beim Multitrack-Gerät mit 20 Kanälen
hat jeder Fader seine Pegelanzeige; beim Stereo-Gerät nur der Hauptmix. Das
Multitrack-Gerät von Windows braucht möglicherweise den offiziellen Treiber; das wurde nicht geprüft.

macOS fragt den Benutzer, bevor eine Anwendung ein Audiogerät abhören darf.

## Ton der Anwendungen

- Linux: OpenStentor verschiebt Anwendungen über PipeWire.
- Windows: Der Benutzer kann jeder Anwendung unter Einstellungen, System, Ton, Lautstärkemixer
  einen eigenen Ausgang geben, und Windows merkt ihn sich. Keine dokumentierte Schnittstelle erlaubt es einem Programm.
- macOS: ein Ausgang für den ganzen Computer. Nur Anwendungen mit eigenen Toneinstellungen können
  ein anderes Gerät nutzen. Für mehr bräuchte es einen virtuellen Soundtreiber; OpenStentor installiert keinen.

`openstentor_computer::system::ROUTING` enthält diese Erklärungen, die Schritte und die Adresse der Einstellungsseite,
damit die Seite Computer sie anzeigen kann.

## Kanäle, die anderen Programmen angeboten werden

Unter Windows und macOS gibt der Treiber von RØDE die Kanäle der Konsole als Geräte weiter. Unter Linux legt der Schalter „Jeden Kanal anderen Programmen anbieten“ (Seite Computer, ganz unten bei Virtuelle Kanäle) ein virtuelles Mikrofon für den Hauptmix und für jeden Fader mit einer Quelle an, zum Beispiel „RØDECaster: Alice“, mit je einem `pw-loopback`-Prozess; `pw-loopback` ist nötig. Geschrieben, in OBS und einer DAW noch nicht ausprobiert.

### Virtuelle Kanäle

Ein angebotener [virtueller Kanal](https://github.com/BaptGosse/OpenStentor/blob/main/docs/virtual-channels.md) ist eine eigene Quelle, unabhängig vom Schalter oben. Windows und macOS lassen nur einen Treiber ein Mikrofon hinzufügen, und OpenStentor installiert keinen: Alle zwei Sekunden sucht es ein virtuelles Kabel (CABLE Input, BlackHole, Loopback Audio, Soundflower) und spielt jeden angebotenen Kanal hinein; das andere Programm wählt die andere Seite des Kabels. Das Kabel muss mit 48 kHz laufen. Ohne Windows- oder macOS-Rechner geschrieben, nie ausprobiert.

## Das Fenster zeichnen

Die Grafikkarte zeichnet das Fenster über OpenGL (ES 2.0 genügt). Kann sie das nicht, startet OpenStentor
von selbst neu mit dem Software-Renderer. Wähle ihn direkt bei einer alten Grafikkarte, in einer virtuellen
Maschine, über einen Remote-Desktop oder dort, wo OpenGL selbst emuliert wird, was langsamer ist als der Software-
Renderer:

```
openstentor --renderer software
```

`--renderer gpu` verbietet den Rückfall. Die Variable `SLINT_BACKEND` (`winit-software`,
`winit-femtovg`) bewirkt dasselbe und schaltet den automatischen Rückfall ab.

## BSD

Jede BSD-Datei wurde in einer virtuellen Maschine ausprobiert, ohne Konsole: installiert, mit `--version` gestartet, alle Seiten mit der simulierten Konsole und ohne Grafikkarte gezeichnet, aktualisiert und entfernt (`.github/workflows/bsd.yml`). Kein BSD hat eine echte Konsole gesehen.

### FreeBSD

Die Konsole läuft über `hidraw(4)`, gelesen in `sys/dev/hid/hidraw.c` von FreeBSD 15.

- Das Modul `hidraw` muss geladen sein (`kldload hidraw`). Der Kernel ab 14.2 enthält den USB-Teil des HID-Stapels (`usbhid`); die früheren wurden nicht angesehen.
- `/dev/hidrawN` lässt sich nur einmal öffnen (ein zweites Öffnen ergibt `EBUSY`) und gehört root, Gruppe `operator`, Modus 0600. Das Paket legt die Gruppe `openstentor` an, und eine `devd`-Regel gibt ihr die Knoten des Herstellers `19f7`. Ein Skript tut dasselbe für die Knoten, die beim Start des Rechners schon da sind ([install.md](install.md#freebsd)).
- Berichte werden wie unter Linux gelesen und geschrieben: ein `read(2)` pro Bericht, und das erste Byte eines Schreibvorgangs ist die Berichtsnummer. Die Schreibvorgänge zur Konsole sind die von Linux, aus demselben Code, in derselben Reihenfolge und im selben Takt.
- FreeBSD lehnt einen Schreibvorgang ab, bevor es ihn sendet, wenn er mehr Bytes hat, als der Ausgabebericht fasst (`ENOBUFS`), oder wenn die Schnittstelle keine Interrupt-Ausgabe-Pipe hat (`ENODEV`); es weicht nicht wie Linux auf eine Control-Übertragung aus. Dann erreicht die Konsole nichts, und OpenStentor sagt es.
- Die Konsolen kommen aus dem Gerätebaum (`sysctl dev.hidraw dev.hidbus dev.usbhid`): USB-Kennung, Seriennummer, Version und Anschluss. Der Berichtsdeskriptor wird nicht gelesen, was ein `ioctl` braucht: Nur die USB-Kennungen der Tabelle werden erkannt, und ein USB-Gerät mit mehreren HID-Schnittstellen wird abgelehnt, statt geraten. Die Knoten von `/dev` werden alle zwei Sekunden angesehen. Das Abziehen beendet das Lesen mit `EIO`; OpenStentor verbindet sich wieder, wenn die Konsole zurückkommt.
- Pad-Speicher: benutzt, wenn er eingehängt ist, von dir (`mount -t msdosfs`) oder von deinem Desktop. OpenStentor hängt nie einen Datenträger ein, formatiert nie einen und hängt nur das Volume aus, das es bekommen hat (`umount`, wofür man das Recht braucht). Der Datenträger wird an seiner Beschreibung in `geom disk list` und an seinem Ordner erkannt, nie an seiner USB-Kennung: Der Speicher wird abgelehnt, solange zwei Konsolen angeschlossen sind. Die SD-Karte ist exFAT, das FreeBSD nur über einen Port liest, und sie nennt keine Bezeichnung: Sie wird nicht angeboten.
- Klang: Vorschau und Pad-Klänge laufen über `pw-play`, wenn PipeWire installiert ist. Pegelanzeigen, die Aufnahme des Konsolenklangs und das Verschieben von Anwendungen zwischen Kanälen brauchen, was PipeWire nur mit ALSA unter Linux sagt: Die Seiten sagen, dass das auf diesem System nicht verfügbar ist. Das OSS-Plugin von PipeWire wurde nicht ausprobiert.
- Ordner, Papierkorb, Benachrichtigungen und Portale folgen den freedesktop-Konventionen, über D-Bus, wo der Desktop es bietet.

### OpenBSD, NetBSD und DragonFly

Sie lassen sich kompilieren, und das Fenster öffnet sich mit der simulierten Konsole (`openstentor --demo`). Die Konsole selbst wird nicht angeboten; die Anwendung sagt „Dieses System kann die Konsole noch nicht erreichen.“ Sie wurde nicht begonnen, weil eine falsche Vermutung auf eine echte Konsole schreibt:

- OpenBSD und NetBSD (`sys/dev/usb/uhid.c`, `sys/dev/hid/uhid.c`) hängen für jede Berichtsnummer einer Schnittstelle einen `uhid`-Knoten an. Die Konsole nutzt vier (1 bis 4): Ein Transport würde vier Knoten öffnen und ohne die Berichtsnummer schreiben, die der Knoten selbst ergänzt. Nichts davon wurde ausprobiert, und ohne `ioctl` sagt nichts, welcher Knoten welche Konsole ist.
- DragonFly behält das frühere `uhid(4)` von FreeBSD, das hier nicht gelesen wurde.

## Wo der Code liegt

`crates/device/src/platform`, `app/src/platform` und `crates/computer/src/system` enthalten je eine Datei pro
System mit denselben Elementen. Ein neues System ist dort eine neue Datei; der übrige Code fragt nie,
auf welchem System er läuft. Was einem System fehlt, ist ein Fehler, dessen Text die Oberfläche anzeigt.
