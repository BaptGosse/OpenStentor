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
| Snap | x86-64 en ARM64 | `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu` | snapcraft-recept gebouwd op GitHub, geïnstalleerd en gestart op de machine, zonder mengpaneel |
| Windows 10 en 11 | x86-64 | `x86_64-pc-windows-msvc` | op Windows Server 2025 |
| Windows 11 | ARM64 | `aarch64-pc-windows-msvc` | cross-gecompileerd op Windows Server 2025 |
| Windows 10 | 32-bit x86 | `i686-pc-windows-msvc` | cross-gecompileerd op Windows Server 2025 |
| macOS 12 en nieuwer | Apple silicon en Intel | beide in één app | op macOS 15 |
| FreeBSD 14 en 15 | x86-64 | `x86_64-unknown-freebsd` | in een virtuele machine van elke versie, als `.pkg` |
| FreeBSD 14 | ARM64 | `aarch64-unknown-freebsd` | cross-gecompileerd op Linux, geïnstalleerd in een virtuele ARM64-machine |
| OpenBSD 8.0, NetBSD 11.1, DragonFly 6.4 | x86-64 | `x86_64-unknown-openbsd`, `-netbsd`, `-dragonfly` | in een virtuele machine, als archief; een mislukking daar houdt niets anders tegen |
| Linux | POWER, IBM Z (big-endian) | `powerpc64le-`, `s390x-unknown-linux-gnu` | alleen door de compiler gecontroleerd, geen pakket |

Geen enkele code hangt af van SSE, NEON of van de volgorde van bytes in het geheugen. 32-bit processors hebben 64-bit atomaire
instructies nodig, die ARMv7 en elke x86 sinds de Pentium hebben; ARMv6 (Raspberry Pi 1 en Zero) wordt
niet ondersteund.

## Wat waar werkt

"Geschreven" betekent dat de code bestaat en compileert, en nooit met een console is geprobeerd.

| | Linux | Windows | macOS | BSD |
|-|-------|---------|-------|-----|
| Console: faders, pads, instellingen, shows | werkt | geschreven | geschreven | FreeBSD: geschreven. De andere: geen toegang tot de console, de demo werkt |
| Aansluiten en loskoppelen | gemeld door het systeem | elke seconde opgezocht | elke seconde opgezocht | FreeBSD: om de twee seconden opgezocht. De andere: nee |
| Bescherming tegen vastlopen | bewaker of kernel, gecontroleerd vóór het openen | zie [hieronder](#freeze-protection) | zie hieronder | FreeBSD: zie hieronder. De andere: geen console |
| Meerdere consoles | ja | ja, opslag geweigerd zolang er twee zijn aangesloten | hetzelfde als Windows | FreeBSD: ja, opslag geweigerd zolang er twee zijn aangesloten. De andere: nee |
| Padopslag en SD-kaart | udisks | geschreven | geschreven | FreeBSD: de padopslag als hij gekoppeld is, niet de kaart. De andere: nee |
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

Op FreeBSD leest `hidraw(4)` de interruptpijp alleen zolang zijn node open is, en een tweede opening wordt geweigerd (`EBUSY`). Of de console daar vastloopt als niets meer leest, is niet waargenomen. OpenStentor doet wat het op Windows en macOS doet: de eerste verbinding start een lezer die blijft tot de console wordt losgekoppeld of OpenStentor stopt, zodat geen ander programma de node ondertussen kan openen. Controle E15-72 beslist de vraag.

## Opslag van de console

De console leent zijn padopslag en zijn SD-kaart uit als USB-schijven. OpenStentor herkent ze aan hun
identiteit en hun mappen, en raakt nooit een andere schijf aan.

- Linux: `lsblk` en `udisksctl`.
- Windows: de schijf wordt gevonden via WMI. Daarna wordt ze vergrendeld en ontkoppeld met de gedocumenteerde
  volumebesturing, die mislukt als een programma nog een bestand open heeft. OpenStentor gebruikt niet "Uitwerpen": de
  opslag maakt deel uit van hetzelfde USB-apparaat als de besturingsinterface en de geluidskaart, en Windows
  zou alles uitschakelen. Dit loopt via Windows PowerShell; een computer waarvan het beleid
  `Add-Type` verbiedt (constrained language mode, Windows in S-modus) kan geen overdrachten gebruiken.
- FreeBSD: `geom disk list` en `mount -p`; zie [BSD](#bsd).
- macOS: `diskutil`, en `system_profiler` voor de USB-identiteit van elke schijf. Als die niets zegt, wordt de SD-kaart
  alleen herkend aan haar naam en map.

De console neemt zijn opslag nooit terug zolang deze computer haar nog gebruikt: OpenStentor ontkoppelt haar eerst,
ook als een vorige sessie of het systeem haar heeft aangekoppeld, en vraagt het je als dat niet lukt. macOS koppelt de SD-kaart aan
om te schrijven; OpenStentor koppelt haar opnieuw aan, alleen-lezen, voordat het ervan leest. Windows kan dat niet: daar blijft de kaart
tijdens een kopie beschrijfbaar voor de andere programma’s, en OpenStentor leest er alleen van.

Als twee consoles zijn aangesloten, weigeren Windows en macOS elke opslag zolang het daar niet is geprobeerd: zie
[architecture/consoles.md](architecture/consoles.md#what-each-system-provides).

### De SD-kaart uitwerpen

Als de kaart aan de computer is uitgeleend en er geen kopie loopt, biedt de pagina Opnames ‘De kaart uitwerpen’. Alleen de SD-kaart kan worden uitgeworpen, nooit de padopslag. Linux: `udisksctl unmount`, dan `udisksctl power-off`; zegt het systeem ‘bezet’, dan noemt OpenStentor de programma’s met een bestand op de kaart. macOS: `diskutil eject`. Windows: het Shell-werkwoord ‘Uitwerpen’, daarna tien seconden wachten. Daarna gaat de kaart terug naar de console en er wordt nooit iets op de kaart geschreven.

### Gezondheid van de kaart

De regel boven de opnames zegt hoeveel ruimte er over is en, als de computer de kaart heeft, wat hij zonder schrijven kan lezen: het bestandssysteem, de grootte van de partitie, de schrijfbeveiliging en de vlaggen ‘niet netjes afgesloten’ en ‘fouten’ van de bootsector. De bootsector wordt alleen gelezen als het systeem de gebruiker de schijf laat lezen en geen programma de kaart voor schrijven heeft aangekoppeld; anders steunt de regel op wat de console meldt. De groottes worden met 15 % tolerantie vergeleken.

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

## Kanalen aangeboden aan andere programma’s

Op Windows en macOS geeft het stuurprogramma van RØDE de kanalen van de console als apparaten door. Op Linux maakt de schakelaar ‘Elk kanaal aanbieden aan andere programma’s’ (pagina Computer, onderaan Virtuele kanalen) een virtuele microfoon voor de hoofdmix en voor elke fader met een bron, bijvoorbeeld ‘RØDECaster: Alice’, met telkens een `pw-loopback`-proces; `pw-loopback` is nodig. Geschreven, nog niet geprobeerd in OBS of een DAW.

### Virtuele kanalen

Een aangeboden [virtueel kanaal](https://github.com/BaptGosse/OpenStentor/blob/main/docs/virtual-channels.md) is een eigen bron, onafhankelijk van de schakelaar hierboven. Windows en macOS laten alleen een stuurprogramma een microfoon toevoegen en OpenStentor installeert er geen: elke twee seconden zoekt het een virtuele kabel (CABLE Input, BlackHole, Loopback Audio, Soundflower) en speelt elk aangeboden kanaal erin af; het andere programma kiest de andere kant van de kabel. De kabel moet op 48 kHz draaien. Geschreven zonder Windows- of macOS-computer, nooit geprobeerd.

## Het venster tekenen

De grafische kaart tekent het venster via OpenGL (ES 2.0 is genoeg). Als dat niet lukt, start OpenStentor
zichzelf opnieuw met de softwarerenderer. Kies die direct op een oude grafische kaart, in een virtuele
machine, via een extern bureaublad, of waar OpenGL zelf wordt geëmuleerd, wat trager is dan de softwarerenderer:

```
openstentor --renderer software
```

`--renderer gpu` verbiedt de terugval. De variabele `SLINT_BACKEND` (`winit-software`,
`winit-femtovg`) doet hetzelfde en schakelt de automatische terugval uit.

## BSD

Elk BSD-bestand is uitgeprobeerd in een virtuele machine, zonder console: geïnstalleerd, gestart met `--version`, alle pagina’s getekend met de gesimuleerde console en zonder videokaart, bijgewerkt en verwijderd (`.github/workflows/bsd.yml`). Geen enkele BSD heeft een echte console gezien.

### FreeBSD

De console loopt via `hidraw(4)`, gelezen in `sys/dev/hid/hidraw.c` van FreeBSD 15.

- De module `hidraw` moet geladen zijn (`kldload hidraw`). De kernel vanaf 14.2 bevat het USB-deel van de HID-stack (`usbhid`); de eerdere zijn niet bekeken.
- `/dev/hidrawN` gaat maar één keer open (een tweede opening geeft `EBUSY`) en is van root, groep `operator`, modus 0600. Het pakket maakt de groep `openstentor` aan, en een `devd`-regel geeft haar de nodes van fabrikant `19f7`. Een script doet hetzelfde voor de nodes die er al zijn als de machine start ([install.md](install.md#freebsd)).
- Rapporten worden gelezen en geschreven als op Linux: één `read(2)` per rapport, en de eerste byte van een schrijfactie is het rapportnummer. De schrijfacties naar de console zijn die van Linux, uit dezelfde code, in dezelfde volgorde en in hetzelfde tempo.
- FreeBSD weigert een schrijfactie voordat het haar verstuurt als ze meer bytes heeft dan het uitvoerrapport bevat (`ENOBUFS`) of als de interface geen interruptpijp voor uitvoer heeft (`ENODEV`); het valt niet terug op een controloverdracht zoals Linux. Dan bereikt niets de console, en OpenStentor zegt het.
- De consoles komen uit de apparatenboom (`sysctl dev.hidraw dev.hidbus dev.usbhid`): USB-id, serienummer, versie en poort. De rapportdescriptor wordt niet gelezen, wat een `ioctl` vraagt: alleen de USB-id’s van de tabel worden herkend, en een USB-apparaat met meerdere HID-interfaces wordt geweigerd in plaats van geraden. De nodes van `/dev` worden om de twee seconden bekeken. Loskoppelen beëindigt het lezen met `EIO`; OpenStentor verbindt opnieuw als de console terugkomt.
- Padopslag: gebruikt als hij gekoppeld is, door jou (`mount -t msdosfs`) of door je bureaublad. OpenStentor koppelt nooit een schijf, formatteert er nooit een en ontkoppelt alleen het volume dat het kreeg (`umount`, waarvoor je het recht nodig hebt). De schijf wordt herkend aan zijn beschrijving in `geom disk list` en aan zijn map, nooit aan zijn USB-id: opslag wordt geweigerd zolang twee consoles zijn aangesloten. De SD-kaart is exFAT, dat FreeBSD alleen via een port leest, en ze geeft geen label: ze wordt niet aangeboden.
- Geluid: voorbeluisteren en padgeluiden spelen met `pw-play` als PipeWire is geïnstalleerd. Niveaumeters, het opnemen van het geluid van de console en het verplaatsen van toepassingen tussen kanalen vragen wat PipeWire alleen met ALSA vertelt, op Linux: de pagina’s zeggen dat dit niet beschikbaar is op dit systeem. De OSS-plug-in van PipeWire is niet uitgeprobeerd.
- Mappen, prullenbak, meldingen en portals volgen de freedesktop-conventies, via D-Bus waar het bureaublad dat biedt.

### OpenBSD, NetBSD en DragonFly

Ze compileren, en het venster opent met de gesimuleerde console (`openstentor --demo`). De console zelf wordt niet aangeboden; de toepassing zegt: “Dit systeem kan de console nog niet bereiken.” Het is niet begonnen, omdat een verkeerde gok naar een echte console schrijft:

- OpenBSD en NetBSD (`sys/dev/usb/uhid.c`, `sys/dev/hid/uhid.c`) hangen voor elk rapportnummer van een interface één `uhid`-node aan. De console gebruikt er vier (1 tot 4): een transport zou vier nodes openen en schrijven zonder het rapportnummer, dat de node zelf toevoegt. Niets hiervan is uitgeprobeerd, en zonder `ioctl` zegt niets welke node welke console is.
- DragonFly houdt de voormalige `uhid(4)` van FreeBSD, die hier niet is gelezen.

## Waar de code staat

`crates/device/src/platform`, `app/src/platform` en `crates/computer/src/system` bevatten één bestand per
systeem met in elk dezelfde onderdelen. Een nieuw systeem is een nieuw bestand daar; de rest van de code vraagt nooit
op welk systeem het draait. Wat een systeem mist, is een fout waarvan de tekst in de interface wordt getoond.
