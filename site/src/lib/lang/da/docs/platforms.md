# Systemer og processorer

Det samme program og de samme sider overalt. Det, der er forskelligt, kommer af, hvad hvert system lader et
program gøre, og det står her.

Arbejdsgangen `Builds` kompilerer og pakker hver linje i den første tabel. At det kan kompileres, beviser intet
om konsollen: indtil videre er kun Linux på x86-64 prøvet med en rigtig. Alt andet venter
på kontrollerne i [tests/15-platforms.md](tests/15-platforms.md).

## Mål

| System | Processor | Rust-mål | Sådan bygges det |
|--------|-----------|----------|------------------|
| Linux, glibc 2.35 | x86-64 | `x86_64-unknown-linux-gnu` | direkte på Ubuntu 22.04 |
| Linux, glibc 2.35 | ARM64 | `aarch64-unknown-linux-gnu` | direkte på Ubuntu 22.04 til ARM |
| Linux, glibc 2.35 | ARMv7, hardware til flydende tal | `armv7-unknown-linux-gnueabihf` | krydskompileret, startet under QEMU |
| Linux, glibc 2.35 | RISC-V 64 | `riscv64gc-unknown-linux-gnu` | krydskompileret, startet under QEMU |
| Linux, glibc 2.35 | 32-bit x86 med SSE2 | `i686-unknown-linux-gnu` | krydskompileret, startet på byggemaskinen |
| Linux, musl | x86-64 og ARM64 | Alpines eget | direkte i Alpine 3.24 |
| Linux, openSUSE Leap 16.0 og Tumbleweed | x86-64 og ARM64 | `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu` | rpm bygget i en Leap 16.0-container, prøvet i Leap- og Tumbleweed-containere, uden mixer |
| Linux, RHEL 10 og dens familie | x86-64 og ARM64 | `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu` | rpm bygget i en AlmaLinux 10-container, prøvet i AlmaLinux-, Rocky Linux- og CentOS Stream-containere, uden mixer |
| Linux, Alpine 3.24 (apk) | x86-64 og ARM64 | Alpines eget | apk lavet af musl-versionen, prøvet i en Alpine-container, uden mixer |
| NixOS, Nix | x86-64 og ARM64 | `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu` | bygget af Nix ud fra `flake.nix`, prøvet på en Nix-maskine og i en virtuel NixOS-maskine, uden mixer |
| Flatpak | x86-64 og ARM64 | `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu` | bygget i Flatpak-sandkassen ud fra `Cargo.lock`, prøvet i den sandkasse, uden mixer |
| Linux, Void (xbps) | x86-64 og ARM64 | `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu` | xbps lavet af glibc- og musl-arkiverne, prøvet i Void-containere, uden mixer |
| Linux, Slackware -current | x86-64 | `x86_64-unknown-linux-gnu` | SlackBuild, der pakker glibc-arkivet om (Slackware -current), kun installeret, opgraderet og fjernet i en container |
| Linux, Gentoo | x86-64 og ARM64 | `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu` | overlay med en kilde- og en binær ebuild, ikke prøvet |
| Snap | x86-64 og ARM64 | `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu` | snapcraft-opskrift bygget på GitHub, installeret og kørt på maskinen, uden mixer |
| Windows 10 og 11 | x86-64 | `x86_64-pc-windows-msvc` | på Windows Server 2025 |
| Windows 11 | ARM64 | `aarch64-pc-windows-msvc` | krydskompileret på Windows Server 2025 |
| Windows 10 | 32-bit x86 | `i686-pc-windows-msvc` | krydskompileret på Windows Server 2025 |
| macOS 12 og nyere | Apple silicon og Intel | begge i ét program | på macOS 15 |
| FreeBSD 14 og 15 | x86-64 | `x86_64-unknown-freebsd` | i en virtuel maskine for hver version, som `.pkg` |
| FreeBSD 14 | ARM64 | `aarch64-unknown-freebsd` | krydskompileret på Linux, installeret i en virtuel ARM64-maskine |
| OpenBSD 8.0, NetBSD 11.1, DragonFly 6.4 | x86-64 | `x86_64-unknown-openbsd`, `-netbsd`, `-dragonfly` | i en virtuel maskine, som arkiv; en fejl dér stopper intet andet |
| Linux | POWER, IBM Z (big-endian) | `powerpc64le-`, `s390x-unknown-linux-gnu` | kun kontrolleret af compileren, ingen pakke |

Ingen kode afhænger af SSE, NEON eller af rækkefølgen af bytes i hukommelsen. 32-bit-processorer kræver 64-bit atomare
instruktioner, som ARMv7 og alle x86-processorer siden Pentium har; ARMv6 (Raspberry Pi 1 og Zero) understøttes
ikke.

## Hvad der virker hvor

»Skrevet« betyder, at koden findes og kan kompileres, men aldrig er prøvet med en konsol.

| | Linux | Windows | macOS | BSD |
|-|-------|---------|-------|-----|
| Konsol: fadere, pads, indstillinger, shows | virker | skrevet | skrevet | FreeBSD: skrevet. De andre: ingen adgang til konsollen, demoen virker |
| Når den sættes i og tages ud | meldes af systemet | slås op hvert sekund | slås op hvert sekund | FreeBSD: slås op hvert andet sekund. De andre: nej |
| Beskyttelse mod, at konsollen fryser | vagt eller kerne, kontrolleret før åbning | se [nedenfor](#freeze-protection) | se nedenfor | FreeBSD: se nedenfor. De andre: ingen konsol |
| Flere konsoller | ja | ja, lager afvises, mens to er tilsluttet | som Windows | FreeBSD: ja, lager afvist, mens to er tilsluttet. De andre: nej |
| Padlager og SD-kort | udisks | skrevet | skrevet | FreeBSD: padlageret, når det er monteret, ikke kortet. De andre: nej |
| Niveaumålere | PipeWire | WASAPI, skrevet | Core Audio, skrevet | nej |
| Optagelse af konsollens lyd på computeren | PipeWire | nej | nej | nej |
| Afspilning af optagelser | `pw-play` | selve programmet | selve programmet | `pw-play`, når det er installeret |
| Forhåndsvisninger | `pw-play` | selve programmet | `afplay` | `pw-play`, når det er installeret |
| Flytning af programmer mellem konsollens kanaler | ja | kun Windows' indstillinger | tilbydes ikke af macOS | nej |
| Kombinerede kilder | ja | nej | nej | nej |
| MIDI-bindinger | ALSA | WinMM, skrevet | Core MIDI, skrevet | nej |
| Automatiseringssocket, kun én kørende udgave | Unix-socket | navngivet rør | Unix-socket | Unix-socket |
| WebSocket og OSC | ja | ja | ja | ja |
| Filvindue | zenity eller kdialog | Windows | macOS | zenity eller kdialog |
| Papirkurv | freedesktop | Papirkurv | Papirkurv | freedesktop |
| Start ved login | skrivebordsfil | registreringsdatabasens nøgle `Run` | startagent | skrivebordsfil |
| Ikon i meddelelsesfeltet, så programmet bliver åbent uden et vindue | ja | nej | nej | nej |
| Beskeder på skrivebordet | skrivebordets tjeneste | en toast lavet af PowerShell, uden knap | `osascript`, uden knap | skrivebordets tjeneste |
| Globale tastaturgenveje | portalen GlobalShortcuts, hvor skrivebordet har den | ingen: siden giver kommandoen, der skal knyttes | ingen: siden giver kommandoen, der skal knyttes | portalen GlobalShortcuts, hvor skrivebordet har den |
| Lyde, en pad afspiller | `pw-play`, på den sædvanlige udgang eller en kanal på konsollen | selve programmet | `afplay` | `pw-play`, når det er installeret |
| Tastaturgenveje, en pad trykker | portalen RemoteDesktop, hvor skrivebordet har den | ingen: siden siger det | ingen: siden siger det | portalen RemoteDesktop, hvor skrivebordet har den |
| Konvertering af lyd | ffmpeg | ffmpeg | ffmpeg | ffmpeg |

## Beskyttelse mod, at konsollen fryser

Når en session er åben, sender konsollen sine opdateringer og venter på, at computeren tager imod dem. Hvis
intet læser længere, svarer dens fadere og knapper ikke, før den genstartes.

På Linux er det set. En lille vagt, som pakkerne installerer, bliver ved med at læse, eller kernen selv med
en opstartsparameter; OpenStentor kontrollerer for hver konsol, at en af dem gør det, før den åbnes
([install.md](install.md#freeze-protection)).

På Windows og macOS:

- kendt: det officielle program kører der og kan lukkes, og ingen af systemerne har en indstilling som
  den på Linux;
- ikke kendt: om systemet bliver ved med at læse en grænseflade, som leverandøren har defineret, og som intet program har åben.
  Hverken Microsoft eller Apple dokumenterer det, og det blev ikke prøvet;
- hvad OpenStentor gør: den første forbindelse starter en læser, der bliver, til konsollen tages ud
  eller OpenStentor afsluttes. Hvis du forbinder igen, sender lyde eller skifter show, står konsollen aldrig uden
  en læser. Når programmet afsluttes, gør den det, ligesom når det officielle program afsluttes.

Kontrollen E15-30 afgør spørgsmålet. Hvis konsollen fryser, efter at OpenStentor er afsluttet, er løsningen at lade
OpenStentor køre.

På FreeBSD læser `hidraw(4)` kun afbrydelsesrøret, mens dens node er åben, og en anden åbning afvises (`EBUSY`). Om konsollen går i stå dér, når intet læser den, er ikke observeret. OpenStentor gør som på Windows og macOS: den første forbindelse starter en læser, der bliver, til konsollen tages ud, eller OpenStentor afsluttes, så intet andet program kan åbne noden imens. Kontrollen E15-72 afgør spørgsmålet.

## Konsollens lager

Konsollen låner sit padlager og sit SD-kort ud som USB-diske. OpenStentor genkender dem på deres
identitet og deres mapper og rører aldrig en anden disk.

- Linux: `lsblk` og `udisksctl`.
- Windows: disken findes gennem WMI. Den låses og afmonteres derefter med de dokumenterede
  volumenkontroller, som fejler, når et program stadig har en fil åben. OpenStentor bruger ikke »Eject«: lageret
  er en del af den samme USB-enhed som kontrolgrænsefladen og lydkortet, og Windows
  ville slukke for det hele. Det går gennem Windows PowerShell; en computer, hvis politik forbyder
  `Add-Type` (constrained language mode, Windows i S-tilstand), kan ikke bruge overførsler.
- FreeBSD: `geom disk list` og `mount -p`; se [BSD](#bsd).
- macOS: `diskutil` og `system_profiler` til hver disks USB-identitet. Når den ikke siger noget, genkendes SD-
  kortet kun på sit navn og sin mappe.

Konsollen tager aldrig sit lager tilbage, mens denne computer stadig bruger det: OpenStentor afmonterer det først,
også når en tidligere kørsel eller systemet har monteret det, og spørger, når det ikke kan. macOS monterer SD-kortet
med skriveadgang; OpenStentor monterer det igen skrivebeskyttet, før det læser det. Det kan Windows ikke: der er kortet
skrivbart for de andre programmer under en kopiering, og OpenStentor læser det kun.

Når to konsoller er tilsluttet, afviser Windows og macOS alt lager, indtil det er prøvet der: se
[architecture/consoles.md](architecture/consoles.md#what-each-system-provides).

### Skub SD-kortet ud

Når kortet er lånt ud til computeren, og ingen kopiering kører, tilbyder siden Optagelser »Skub kortet ud«. Kun SD-kortet kan skubbes ud, aldrig padsenes lager. Linux: `udisksctl unmount` og derefter `udisksctl power-off`; svarer systemet »optaget«, nævner OpenStentor de programmer, der har en fil på kortet. macOS: `diskutil eject`. Windows: Shellens verbum »Skub ud« og en ventetid på ti sekunder. Derefter gives kortet tilbage til konsollen, og der skrives aldrig noget på kortet.

### Kortets tilstand

Linjen over optagelserne siger, hvor meget plads der er tilbage, og når computeren har kortet, hvad den kan læse uden at skrive: filsystemet, partitionens størrelse, skrivebeskyttelsen og flagene »ikke lukket korrekt« og »fejl« i bootsektoren. Bootsektoren læses kun, hvis systemet lader brugeren læse disken, og intet program har kortet monteret til skrivning; ellers bygger linjen på det, konsollen melder. Størrelserne sammenlignes med en tolerance på 15 %.

## Niveaumålere

På Linux giver lydkortet USB-produktets id og kanalopsætningen. Windows og macOS giver kun
et navn, så konsollen genkendes på `RODECaster` i det, og chatenheden holdes ude. Med enheden med 20 kanaler til
multitrack har hver fader sin måler; med stereoenheden har kun hovedmixet en. Multitrack-enheden
på Windows kan kræve den officielle driver; det blev ikke kontrolleret.

macOS spørger brugeren, før et program må lytte til en lydenhed.

## Programmernes lyd

- Linux: OpenStentor flytter programmer gennem PipeWire.
- Windows: brugeren kan give hvert program sit eget output i Settings, System, Sound, Volume mixer,
  og Windows husker det. Ingen dokumenteret grænseflade lader et program gøre det.
- macOS: ét output for hele computeren. Kun programmer med egne lydindstillinger kan bruge
  en anden enhed. Der skulle bruges en virtuel lyddriver for at gøre mere; OpenStentor installerer ikke en.

`openstentor_computer::system::ROUTING` rummer disse forklaringer, trinnene og adressen på indstillingssiden,
som siden Computer viser.

## Kanaler tilbudt til andre programmer

På Windows og macOS giver RØDEs driver konsollens kanaler videre som enheder. På Linux laver kontakten »Tilbyd hver kanal til andre programmer« (siden Computer, nederst under Virtuelle kanaler) en virtuel mikrofon til hovedmixet og til hver fader, der bærer en kilde, for eksempel »RØDECaster: Alice«, med en `pw-loopback`-proces hver; `pw-loopback` er nødvendig. Skrevet, endnu ikke prøvet i OBS eller en DAW.

### Virtuelle kanaler

En tilbudt [virtuel kanal](https://github.com/BaptGosse/OpenStentor/blob/main/docs/virtual-channels.md) er en kilde for sig, uafhængig af kontakten ovenfor. Windows og macOS lader kun en driver tilføje en mikrofon, og OpenStentor installerer ingen: Hvert andet sekund leder det efter et virtuelt kabel (CABLE Input, BlackHole, Loopback Audio, Soundflower) og afspiller hver tilbudt kanal ind i det; det andet program vælger kablets anden side. Kablet skal køre ved 48 kHz. Skrevet uden en Windows- eller macOS-computer, aldrig prøvet.

## Tegning af vinduet

Grafikkortet tegner vinduet gennem OpenGL (ES 2.0 er nok). Når det ikke kan, starter OpenStentor
igen af sig selv med softwaretegneren. Vælg den direkte på et gammelt grafikkort, i en virtuel
maskine, over et fjernskrivebord eller hvor OpenGL selv er emuleret, hvilket er langsommere end
softwaretegneren:

```
openstentor --renderer software
```

`--renderer gpu` forbyder tilbagefaldet. Variablen `SLINT_BACKEND` (`winit-software`,
`winit-femtovg`) gør det samme og slår det automatiske tilbagefald fra.

## BSD

Hver BSD-fil er prøvet i en virtuel maskine, uden konsol: installeret, startet med `--version`, alle sider tegnet med den simulerede konsol og uden grafikkort, opdateret og fjernet (`.github/workflows/bsd.yml`). Ingen BSD har set en rigtig konsol.

### FreeBSD

Konsollen går gennem `hidraw(4)`, læst i `sys/dev/hid/hidraw.c` fra FreeBSD 15.

- Modulet `hidraw` skal være indlæst (`kldload hidraw`). Kernen fra 14.2 og senere indeholder USB-delen af HID-stakken (`usbhid`); de tidligere er ikke set på.
- `/dev/hidrawN` kan kun åbnes én gang (en anden åbning giver `EBUSY`) og tilhører root, gruppe `operator`, tilstand 0600. Pakken opretter gruppen `openstentor`, og en `devd`-regel giver den noderne fra producenten `19f7`. Et script gør det samme for de noder, der er der, når maskinen starter ([install.md](install.md#freebsd)).
- Rapporter læses og skrives som på Linux: ét `read(2)` pr. rapport, og første byte i en skrivning er rapportnummeret. Skrivningerne til konsollen er dem fra Linux, fra den samme kode, i samme rækkefølge og i samme tempo.
- FreeBSD afviser en skrivning, før den sendes, når den har flere bytes, end udgangsrapporten rummer (`ENOBUFS`), eller når grænsefladen ikke har et afbrydelsesrør til udgang (`ENODEV`); den falder ikke tilbage til en kontroloverførsel, som Linux gør. Så når intet frem til konsollen, og OpenStentor siger det.
- Konsollerne kommer fra enhedstræet (`sysctl dev.hidraw dev.hidbus dev.usbhid`): USB-id, serienummer, version og port. Rapportbeskrivelsen læses ikke, hvilket kræver et `ioctl`: kun tabellens USB-id’er genkendes, og en USB-enhed med flere HID-grænseflader afvises i stedet for at blive gættet. Noderne i `/dev` kigges på hvert andet sekund. Når konsollen tages ud, slutter læsningen med `EIO`; OpenStentor forbinder igen, når konsollen vender tilbage.
- Padlager: bruges, når det er monteret, af dig (`mount -t msdosfs`) eller af dit skrivebord. OpenStentor monterer aldrig en disk, formaterer aldrig nogen og afmonterer kun det volumen, det har fået (`umount`, som kræver ret til det). Disken genkendes på sin beskrivelse i `geom disk list` og på sin mappe, aldrig på sit USB-id: lageret afvises, mens to konsoller er tilsluttet. SD-kortet er exFAT, som FreeBSD kun læser med en port, og det giver intet navn: det tilbydes ikke.
- Lyd: forhåndslytning og padlyde afspilles med `pw-play`, når PipeWire er installeret. Niveaumålere, optagelse af konsollens lyd og flytning af programmer mellem kanaler kræver det, PipeWire kun fortæller med ALSA, på Linux: siderne siger, at det ikke er tilgængeligt på dette system. PipeWires OSS-plugin er ikke prøvet.
- Mapper, papirkurv, meddelelser og portaler følger freedesktop-konventionerne, via D-Bus, hvor skrivebordet har det.

### OpenBSD, NetBSD og DragonFly

De kan kompileres, og vinduet åbner med den simulerede konsol (`openstentor --demo`). Selve konsollen tilbydes ikke; programmet siger »Dette system kan endnu ikke nå konsollen.« Det er ikke begyndt, fordi et forkert gæt skriver til en rigtig konsol:

- OpenBSD og NetBSD (`sys/dev/usb/uhid.c`, `sys/dev/hid/uhid.c`) hænger en `uhid`-node på for hvert rapportnummer i en grænseflade. Konsollen bruger fire (1 til 4): en transport ville åbne fire noder og skrive uden rapportnummeret, som noden selv tilføjer. Intet af dette er prøvet, og uden `ioctl` siger intet, hvilken node der er hvilken konsol.
- DragonFly beholder den tidligere `uhid(4)` fra FreeBSD, som ikke er læst her.

## Hvor koden ligger

`crates/device/src/platform`, `app/src/platform` og `crates/computer/src/system` rummer én fil pr.
system med de samme elementer i hver. Et nyt system er en ny fil dér; resten af koden spørger aldrig,
hvilket system den kører på. Det, et system mangler, er en fejl, hvis tekst grænsefladen viser.
