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
| Linux, Mageia 10 | x86-64 og ARM64 | `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu` | Fedoras rpm, prøvet i en Mageia 10-container, uden mixer |
| Snap | x86-64 og ARM64 | `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu` | snapcraft-opskrift bygget på GitHub, installeret og kørt på maskinen, uden mixer |
| Windows 10 og 11 | x86-64 | `x86_64-pc-windows-msvc` | på Windows Server 2025 |
| Windows 11 | ARM64 | `aarch64-pc-windows-msvc` | krydskompileret på Windows Server 2025 |
| Windows 10 | 32-bit x86 | `i686-pc-windows-msvc` | krydskompileret på Windows Server 2025 |
| macOS 12 og nyere | Apple silicon og Intel | begge i ét program | på macOS 15 |
| FreeBSD, NetBSD | x86-64 | `x86_64-unknown-freebsd`, `x86_64-unknown-netbsd` | kun kontrolleret af compileren, ingen pakke |
| Linux | POWER, IBM Z (big-endian) | `powerpc64le-`, `s390x-unknown-linux-gnu` | kun kontrolleret af compileren, ingen pakke |

Ingen kode afhænger af SSE, NEON eller af rækkefølgen af bytes i hukommelsen. 32-bit-processorer kræver 64-bit atomare
instruktioner, som ARMv7 og alle x86-processorer siden Pentium har; ARMv6 (Raspberry Pi 1 og Zero) understøttes
ikke.

## Hvad der virker hvor

»Skrevet« betyder, at koden findes og kan kompileres, men aldrig er prøvet med en konsol.

| | Linux | Windows | macOS | BSD |
|-|-------|---------|-------|-----|
| Konsol: fadere, pads, indstillinger, shows | virker | skrevet | skrevet | ingen adgang til konsollen; demoen virker |
| Når den sættes i og tages ud | meldes af systemet | slås op hvert sekund | slås op hvert sekund | nej |
| Beskyttelse mod, at konsollen fryser | vagt eller kerne, kontrolleret før åbning | se [nedenfor](#freeze-protection) | se nedenfor | ikke relevant |
| Flere konsoller | ja | ja, lager afvises, mens to er tilsluttet | som Windows | nej |
| Padlager og SD-kort | udisks | skrevet | skrevet | nej |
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

## Konsollens lager

Konsollen låner sit padlager og sit SD-kort ud som USB-diske. OpenStentor genkender dem på deres
identitet og deres mapper og rører aldrig en anden disk.

- Linux: `lsblk` og `udisksctl`.
- Windows: disken findes gennem WMI. Den låses og afmonteres derefter med de dokumenterede
  volumenkontroller, som fejler, når et program stadig har en fil åben. OpenStentor bruger ikke »Eject«: lageret
  er en del af den samme USB-enhed som kontrolgrænsefladen og lydkortet, og Windows
  ville slukke for det hele. Det går gennem Windows PowerShell; en computer, hvis politik forbyder
  `Add-Type` (constrained language mode, Windows i S-tilstand), kan ikke bruge overførsler.
- macOS: `diskutil` og `system_profiler` til hver disks USB-identitet. Når den ikke siger noget, genkendes SD-
  kortet kun på sit navn og sin mappe.

Konsollen tager aldrig sit lager tilbage, mens denne computer stadig bruger det: OpenStentor afmonterer det først,
også når en tidligere kørsel eller systemet har monteret det, og spørger, når det ikke kan. macOS monterer SD-kortet
med skriveadgang; OpenStentor monterer det igen skrivebeskyttet, før det læser det. Det kan Windows ikke: der er kortet
skrivbart for de andre programmer under en kopiering, og OpenStentor læser det kun.

Når to konsoller er tilsluttet, afviser Windows og macOS alt lager, indtil det er prøvet der: se
[architecture/consoles.md](architecture/consoles.md#what-each-system-provides).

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

## Hvor koden ligger

`crates/device/src/platform`, `app/src/platform` og `crates/computer/src/system` rummer én fil pr.
system med de samme elementer i hver. Et nyt system er en ny fil dér; resten af koden spørger aldrig,
hvilket system den kører på. Det, et system mangler, er en fejl, hvis tekst grænsefladen viser.
