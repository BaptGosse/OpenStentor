# Systemen en processors

Overal dezelfde app en dezelfde pagina’s. Wat verschilt, komt voort uit wat elk systeem een
programma toestaat, en staat hier op een rij.

De workflow `Builds` compileert en verpakt elke regel van de eerste tabel. Compileren bewijst niets
over de console: tot nu toe is alleen Linux op x86-64 met een echte console geprobeerd. Al het andere wacht
op de controles van [tests/15-platforms.md](tests/15-platforms.md).

## Doelen

| Systeem | Processor | Rust-target | Hoe het wordt gebouwd |
|--------|-----------|-------------|-----------------|
| Linux, glibc 2.35 | x86-64 | `x86_64-unknown-linux-gnu` | native op Ubuntu 22.04 |
| Linux, glibc 2.35 | ARM64 | `aarch64-unknown-linux-gnu` | native op Ubuntu 22.04 voor ARM |
| Linux, glibc 2.35 | ARMv7, hardwarematige floating point | `armv7-unknown-linux-gnueabihf` | cross-gecompileerd, gestart onder QEMU |
| Linux, glibc 2.35 | RISC-V 64 | `riscv64gc-unknown-linux-gnu` | cross-gecompileerd, gestart onder QEMU |
| Linux, glibc 2.35 | 32-bit x86 met SSE2 | `i686-unknown-linux-gnu` | cross-gecompileerd, gestart op de buildmachine |
| Linux, musl | x86-64 en ARM64 | die van Alpine zelf | native in Alpine 3.24 |
| Linux, openSUSE Leap 16.0 en Tumbleweed | x86-64 en ARM64 | `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu` | rpm gebouwd in een Leap 16.0-container, geprobeerd in Leap- en Tumbleweed-containers, zonder mengpaneel |
| Linux, RHEL 10 en zijn familie | x86-64 en ARM64 | `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu` | rpm gebouwd in een AlmaLinux 10-container, geprobeerd in AlmaLinux-, Rocky Linux- en CentOS Stream-containers, zonder mengpaneel |
| Linux, Alpine 3.24 (apk) | x86-64 en ARM64 | die van Alpine zelf | apk gemaakt van de musl-versie, geprobeerd in een Alpine-container, zonder mengpaneel |
| NixOS, Nix | x86-64 en ARM64 | `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu` | door Nix gebouwd uit `flake.nix`, geprobeerd op een Nix-machine en in een virtuele NixOS-machine, zonder mengpaneel |
| Flatpak | x86-64 en ARM64 | `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu` | gebouwd in de Flatpak-sandbox uit `Cargo.lock`, geprobeerd in die sandbox, zonder mengpaneel |
| Linux, Void (xbps) | x86-64 en ARM64 | `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu` | xbps gemaakt van de glibc- en musl-archieven, geprobeerd in Void-containers, zonder mengpaneel |
| Linux, Slackware -current | x86-64 | `x86_64-unknown-linux-gnu` | SlackBuild die het glibc-archief opnieuw verpakt (Slackware -current), alleen geïnstalleerd, bijgewerkt en verwijderd in een container |
| Linux, Gentoo | x86-64 en ARM64 | `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu` | overlay met een bron- en een binaire ebuild, niet geprobeerd |
| Linux, Mageia 10 | x86-64 en ARM64 | `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu` | de rpm van Fedora, geprobeerd in een Mageia 10-container, zonder mengpaneel |
| Snap | x86-64 en ARM64 | `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu` | snapcraft-recept gebouwd op GitHub, geïnstalleerd en gestart op de machine, zonder mengpaneel |
| Windows 10 en 11 | x86-64 | `x86_64-pc-windows-msvc` | op Windows Server 2025 |
| Windows 11 | ARM64 | `aarch64-pc-windows-msvc` | cross-gecompileerd op Windows Server 2025 |
| Windows 10 | 32-bit x86 | `i686-pc-windows-msvc` | cross-gecompileerd op Windows Server 2025 |
| macOS 12 en nieuwer | Apple silicon en Intel | beide in één app | op macOS 15 |
| FreeBSD, NetBSD | x86-64 | `x86_64-unknown-freebsd`, `x86_64-unknown-netbsd` | alleen door de compiler gecontroleerd, geen pakket |
| Linux | POWER, IBM Z (big-endian) | `powerpc64le-`, `s390x-unknown-linux-gnu` | alleen door de compiler gecontroleerd, geen pakket |

Geen enkele code hangt af van SSE, NEON of van de volgorde van bytes in het geheugen. 32-bit processors hebben 64-bit atomaire
instructies nodig, die ARMv7 en elke x86 sinds de Pentium hebben; ARMv6 (Raspberry Pi 1 en Zero) wordt
niet ondersteund.

## Wat waar werkt

"Geschreven" betekent dat de code bestaat en compileert, en nooit met een console is geprobeerd.

| | Linux | Windows | macOS | BSD |
|-|-------|---------|-------|-----|
| Console: faders, pads, instellingen, shows | werkt | geschreven | geschreven | geen toegang tot de console; de demo werkt |
| Aansluiten en loskoppelen | gemeld door het systeem | elke seconde opgezocht | elke seconde opgezocht | nee |
| Bescherming tegen vastlopen | bewaker of kernel, gecontroleerd vóór het openen | zie [hieronder](#freeze-protection) | zie hieronder | niet van toepassing |
| Meerdere consoles | ja | ja, opslag geweigerd zolang er twee zijn aangesloten | hetzelfde als Windows | nee |
| Padopslag en SD-kaart | udisks | geschreven | geschreven | nee |
| Niveaumeters | PipeWire | WASAPI, geschreven | Core Audio, geschreven | nee |
| Het geluid van de console op de computer opnemen | PipeWire | nee | nee | nee |
| Opnames afspelen | `pw-play` | de app zelf | de app zelf | `pw-play` indien geïnstalleerd |
| Voorbeeldweergaven | `pw-play` | de app zelf | `afplay` | `pw-play` indien geïnstalleerd |
| Apps verplaatsen tussen kanalen van de console | ja | alleen via de Windows-instellingen | niet aangeboden door macOS | nee |
| Gecombineerde bronnen | ja | nee | nee | nee |
| MIDI-koppelingen | ALSA | WinMM, geschreven | Core MIDI, geschreven | nee |
| Automatiseringssocket, één enkele instantie | Unix-socket | named pipe | Unix-socket | Unix-socket |
| WebSocket en OSC | ja | ja | ja | ja |
| Bestandsdialoog | zenity of kdialog | Windows | macOS | zenity of kdialog |
| Prullenmand | freedesktop | Prullenbak | Prullenmand | freedesktop |
| Starten bij inloggen | desktopbestand | registersleutel `Run` | launch agent | desktopbestand |
| Pictogram in het systeemvak, om open te blijven zonder venster | ja | nee | nee | nee |
| Bureaubladmeldingen | de dienst van het bureaublad | een toast gemaakt door PowerShell, zonder knop | `osascript`, zonder knop | de dienst van het bureaublad |
| Globale sneltoetsen | het GlobalShortcuts-portaal, waar het bureaublad het heeft | geen: de pagina geeft de opdracht om te koppelen | geen: de pagina geeft de opdracht om te koppelen | het GlobalShortcuts-portaal, waar het bureaublad het heeft |
| Door een pad afgespeelde geluiden | `pw-play`, op de gebruikelijke uitgang of een kanaal van de console | de app zelf | `afplay` | `pw-play` indien geïnstalleerd |
| Door een pad ingedrukte sneltoetsen | het RemoteDesktop-portaal, waar het bureaublad het heeft | geen: de pagina zegt het | geen: de pagina zegt het | het RemoteDesktop-portaal, waar het bureaublad het heeft |
| Geluid omzetten | ffmpeg | ffmpeg | ffmpeg | ffmpeg |

## Bescherming tegen vastlopen

Zodra een sessie open is, stuurt de console zijn updates en wacht hij tot de computer ze afneemt. Als
niets meer leest, reageren zijn faders en knoppen niet meer tot hij opnieuw wordt gestart.

Op Linux is dit waargenomen. Een kleine bewaker, door de pakketten geïnstalleerd, blijft lezen, of de kernel zelf met
een opstartparameter; OpenStentor controleert voor elke console dat een van beide dat doet voordat het hem opent
([install.md](install.md#freeze-protection)).

Op Windows en macOS:

- bekend: de officiële app draait daar en kan worden gesloten, en geen van beide systemen heeft een instelling zoals
  die van Linux;
- niet bekend: of het systeem blijft lezen van een door de fabrikant gedefinieerde interface die geen enkel programma geopend heeft.
  Noch Microsoft noch Apple documenteert het, en het is niet geprobeerd;
- wat OpenStentor doet: de eerste verbinding start een lezer die blijft tot de console wordt losgekoppeld
  of OpenStentor stopt. Opnieuw verbinden, geluiden versturen of van show wisselen laat de console nooit zonder
  lezer. Afsluiten doet dat wel, net als het afsluiten van de officiële app.

Controle E15-30 beslist de kwestie. Als de console vastloopt nadat OpenStentor is gestopt, is de remedie om
OpenStentor te laten draaien.

## Opslag van de console

De console leent zijn padopslag en zijn SD-kaart uit als USB-schijven. OpenStentor herkent ze aan hun
identiteit en hun mappen, en raakt nooit een andere schijf aan.

- Linux: `lsblk` en `udisksctl`.
- Windows: de schijf wordt gevonden via WMI. Daarna wordt ze vergrendeld en ontkoppeld met de gedocumenteerde
  volumebesturing, die mislukt als een programma nog een bestand open heeft. OpenStentor gebruikt niet "Uitwerpen": de
  opslag maakt deel uit van hetzelfde USB-apparaat als de besturingsinterface en de geluidskaart, en Windows
  zou alles uitschakelen. Dit loopt via Windows PowerShell; een computer waarvan het beleid
  `Add-Type` verbiedt (constrained language mode, Windows in S-modus) kan geen overdrachten gebruiken.
- macOS: `diskutil`, en `system_profiler` voor de USB-identiteit van elke schijf. Als die niets zegt, wordt de SD-kaart
  alleen herkend aan haar naam en map.

De console neemt zijn opslag nooit terug zolang deze computer haar nog gebruikt: OpenStentor ontkoppelt haar eerst,
ook als een vorige sessie of het systeem haar heeft aangekoppeld, en vraagt het je als dat niet lukt. macOS koppelt de SD-kaart aan
om te schrijven; OpenStentor koppelt haar opnieuw aan, alleen-lezen, voordat het ervan leest. Windows kan dat niet: daar blijft de kaart
tijdens een kopie beschrijfbaar voor de andere programma’s, en OpenStentor leest er alleen van.

Als twee consoles zijn aangesloten, weigeren Windows en macOS elke opslag zolang het daar niet is geprobeerd: zie
[architecture/consoles.md](architecture/consoles.md#what-each-system-provides).

## Niveaumeters

Op Linux geeft de geluidskaart de USB-productcode en de kanaalindeling. Windows en macOS geven alleen een
naam, dus de console wordt herkend aan `RODECaster` erin, met uitzondering van het chatapparaat. Met het multitrackapparaat met 20 kanalen
heeft elke fader zijn niveaumeter; met het stereoapparaat alleen de hoofdmix. Het
multitrackapparaat van Windows heeft misschien het officiële stuurprogramma nodig; dat is niet gecontroleerd.

macOS vraagt de gebruiker om toestemming voordat een app naar een geluidsapparaat mag luisteren.

## Geluid van de apps

- Linux: OpenStentor verplaatst apps via PipeWire.
- Windows: de gebruiker kan elke app een eigen uitgang geven bij Instellingen, Systeem, Geluid, Volumemixer,
  en Windows onthoudt dat. Geen enkele gedocumenteerde interface laat een programma dat doen.
- macOS: één uitgang voor de hele computer. Alleen apps met eigen geluidsinstellingen kunnen
  een ander apparaat gebruiken. Voor meer is een virtueel geluidsstuurprogramma nodig; OpenStentor installeert er geen.

`openstentor_computer::system::ROUTING` bevat deze uitleg, de stappen en het adres van de instellingen-
pagina, die de pagina Computer toont.

## Het venster tekenen

De grafische kaart tekent het venster via OpenGL (ES 2.0 is genoeg). Als dat niet lukt, start OpenStentor
zichzelf opnieuw met de softwarerenderer. Kies die direct op een oude grafische kaart, in een virtuele
machine, via een extern bureaublad, of waar OpenGL zelf wordt geëmuleerd, wat trager is dan de softwarerenderer:

```
openstentor --renderer software
```

`--renderer gpu` verbiedt de terugval. De variabele `SLINT_BACKEND` (`winit-software`,
`winit-femtovg`) doet hetzelfde en schakelt de automatische terugval uit.

## Waar de code staat

`crates/device/src/platform`, `app/src/platform` en `crates/computer/src/system` bevatten één bestand per
systeem met in elk dezelfde onderdelen. Een nieuw systeem is een nieuw bestand daar; de rest van de code vraagt nooit
op welk systeem het draait. Wat een systeem mist, is een fout waarvan de tekst in de interface wordt getoond.
