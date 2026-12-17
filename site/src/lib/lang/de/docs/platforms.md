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
| Linux, Mageia 10 | x86-64 und ARM64 | `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu` | das rpm für Fedora, in einem Mageia-10-Container ausprobiert, ohne Mischpult |
| Snap | x86-64 und ARM64 | `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu` | snapcraft-Rezept, auf GitHub gebaut, auf dem Runner installiert und gestartet, ohne Mischpult |
| Windows 10 und 11 | x86-64 | `x86_64-pc-windows-msvc` | auf Windows Server 2025 |
| Windows 11 | ARM64 | `aarch64-pc-windows-msvc` | cross-kompiliert auf Windows Server 2025 |
| Windows 10 | 32-Bit-x86 | `i686-pc-windows-msvc` | cross-kompiliert auf Windows Server 2025 |
| macOS 12 und neuer | Apple Silicon und Intel | beide in einer Anwendung | auf macOS 15 |
| FreeBSD, NetBSD | x86-64 | `x86_64-unknown-freebsd`, `x86_64-unknown-netbsd` | nur vom Compiler geprüft, kein Paket |
| Linux | POWER, IBM Z (Big-Endian) | `powerpc64le-`, `s390x-unknown-linux-gnu` | nur vom Compiler geprüft, kein Paket |

Kein Code hängt von SSE, NEON oder der Byte-Reihenfolge im Speicher ab. 32-Bit-Prozessoren brauchen atomare
64-Bit-Befehle, die ARMv7 und jeder x86 seit dem Pentium haben. ARMv6 (Raspberry Pi 1 und Zero) wird
nicht unterstützt.

## Was wo funktioniert

„Geschrieben“ heißt: Der Code existiert und lässt sich kompilieren, wurde aber nie mit einer Konsole ausprobiert.

|   | Linux | Windows | macOS | BSD |
|-|-------|---------|-------|-----|
| Konsole: Fader, Pads, Einstellungen, Shows | funktioniert | geschrieben | geschrieben | kein Zugriff auf die Konsole; die Demo funktioniert |
| Anstecken und Abziehen | meldet das System | wird jede Sekunde abgefragt | wird jede Sekunde abgefragt | nein |
| Schutz vor dem Einfrieren | Wächter oder Kernel, vor dem Öffnen geprüft | siehe [unten](#freeze-protection) | siehe unten | nicht zutreffend |
| Mehrere Konsolen | ja | ja, Speicher wird abgelehnt, solange zwei angeschlossen sind | wie Windows | nein |
| Pad-Speicher und SD-Karte | udisks | geschrieben | geschrieben | nein |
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

## Speicher der Konsole

Die Konsole stellt ihren Pad-Speicher und ihre SD-Karte als USB-Laufwerke zur Verfügung. OpenStentor erkennt sie an ihrer
Identität und ihren Ordnern und rührt nie ein anderes Laufwerk an.

- Linux: `lsblk` und `udisksctl`.
- Windows: Das Laufwerk wird über WMI gefunden. Es wird dann mit den dokumentierten Volume-Funktionen
  gesperrt und ausgehängt, die fehlschlagen, solange ein Programm noch eine Datei geöffnet hat. OpenStentor nutzt nicht „Auswerfen“: Der
  Speicher gehört zum selben USB-Gerät wie die Steuerschnittstelle und die Soundkarte, und Windows
  würde alles zusammen abschalten. Das läuft über Windows PowerShell; ein Computer, dessen Richtlinie
  `Add-Type` verbietet (eingeschränkter Sprachmodus, Windows im S-Modus), kann keine Übertragungen nutzen.
- macOS: `diskutil` und `system_profiler` für die USB-Identität jedes Laufwerks. Sagt er nichts, wird die SD-Karte
  nur an ihrem Namen und Ordner erkannt.

Die Konsole nimmt ihren Speicher nie zurück, solange dieser Computer ihn noch nutzt: OpenStentor hängt ihn zuerst aus,
auch wenn ihn ein früherer Lauf oder das System eingehängt hat, und fragt nach, wenn es das nicht kann. macOS hängt die SD-Karte
zum Schreiben ein; OpenStentor hängt sie vor dem Lesen erneut schreibgeschützt ein. Unter Windows geht das nicht: Dort bleibt die Karte
während eines Kopiervorgangs für die anderen Programme beschreibbar, und OpenStentor liest sie nur.

Sind zwei Konsolen angeschlossen, verweigern Windows und macOS jeden Speicherzugriff, bis er dort ausprobiert wurde: siehe
[architecture/consoles.md](architecture/consoles.md#what-each-system-provides).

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

## Wo der Code liegt

`crates/device/src/platform`, `app/src/platform` und `crates/computer/src/system` enthalten je eine Datei pro
System mit denselben Elementen. Ein neues System ist dort eine neue Datei; der übrige Code fragt nie,
auf welchem System er läuft. Was einem System fehlt, ist ein Fehler, dessen Text die Oberfläche anzeigt.
