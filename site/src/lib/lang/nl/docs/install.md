# OpenStentor installeren

**Dit is een bètaversie (0.8.0).** De pakketten zijn uit, maar er is weinig bevestigd op een echte console, en de bestanden voor Windows, macOS en BSD zijn alleen op testmachines geopend, zonder console. Gebruik haar niet voor het eerst tijdens een live-uitzending en bewaar eerst je instellingen. De kortste weg is de repository voor rpm, deb of Arch die hieronder staat: OpenStentor wordt dan met het systeem bijgewerkt. Alle bestanden staan ook op de [pagina met versies](https://github.com/BaptGosse/OpenStentor/releases).

[Windows](#windows), [macOS](#macos), [FreeBSD](#freebsd), [OpenBSD, NetBSD en DragonFly](#openbsd-netbsd-and-dragonfly) of Linux hieronder. Wat op welk systeem werkt, staat in
[platforms.md](platforms.md).

## Bestandsnamen

Elke release heeft één bestand per systeem en processor. De namen veranderen nooit van vorm, zodat een
downloadknop kan worden berekend uit het systeem en de processor:

| Systeem | Processor | Voorkeursbestand | Andere bestanden |
|--------|-----------|----------------|-------------|
| Windows 10, 11 | x86-64 | `openstentor-<version>-windows-x86_64.msi` | `openstentor-<version>-windows-setup.exe`, elke processor; `openstentor-<version>-windows-x86_64-portable.exe` en `openstentor-<version>-windows-x86_64.zip`, niets te installeren |
| Windows 11 | ARM64 | `openstentor-<version>-windows-aarch64.msi` | dezelfde `-windows-setup.exe`; `-windows-aarch64-portable.exe` en `-windows-aarch64.zip` |
| Windows 10 | 32-bit x86 | `openstentor-<version>-windows-i686.msi` | dezelfde `-windows-setup.exe`; `-windows-i686-portable.exe` en `-windows-i686.zip` |
| Windows 10, 11 | alle drie | `openstentor-<version>-windows.msixbundle`, pas als het ondertekend is | `openstentor-<version>-windows.appinstaller` ernaast |
| macOS 12 en nieuwer | Apple silicon en Intel | `openstentor-<version>-macos-universal.dmg` | |
| Linux, glibc 2.35 en nieuwer | x86-64 | `OpenStentor-<version>-x86_64.AppImage` | `openstentor_<version>_amd64.deb`, `openstentor-<version>-1.fc44.x86_64.rpm`, `openstentor-<version>-1.el10.x86_64.rpm`, `openstentor-<version>-1.suse.x86_64.rpm`, `openstentor-<version>-linux-x86_64.tar.gz`, `openstentor-<version>-1-x86_64.pkg.tar.zst`, `OpenStentor-<version>-x86_64.flatpak`, `openstentor_<version>_amd64.snap`, `openstentor-<version>_1.x86_64.xbps`, `openstentor-<version>_1.x86_64-musl.xbps`, `openstentor-<version>-x86_64-1_bg.txz` |
| Linux, glibc 2.35 en nieuwer | ARM64 | `OpenStentor-<version>-aarch64.AppImage` | `openstentor_<version>_arm64.deb`, `openstentor-<version>-1.fc44.aarch64.rpm`, `openstentor-<version>-1.el10.aarch64.rpm`, `openstentor-<version>-1.suse.aarch64.rpm`, `openstentor-<version>-linux-aarch64.tar.gz`, `openstentor-<version>-1-aarch64.pkg.tar.zst`, `OpenStentor-<version>-aarch64.flatpak`, `openstentor_<version>_arm64.snap`, `openstentor-<version>_1.aarch64.xbps`, `openstentor-<version>_1.aarch64-musl.xbps` |
| Linux, glibc 2.35 en nieuwer | ARMv7 met hardwarematige floating point | `openstentor_<version>_armhf.deb` | `openstentor-<version>-linux-armv7.tar.gz` |
| Linux, glibc 2.35 en nieuwer | RISC-V 64 | `openstentor_<version>_riscv64.deb` | `openstentor-<version>-linux-riscv64.tar.gz` |
| Linux, glibc 2.35 en nieuwer | 32-bit x86 | `openstentor_<version>_i386.deb` | `openstentor-<version>-linux-i686.tar.gz` |
| Linux, musl (Alpine 3.24 en nieuwer) | x86-64 | `openstentor-<version>-linux-musl-x86_64.tar.gz` | `openstentor-<version>-r0.x86_64.apk`, `openstentor-openrc-<version>-r0.x86_64.apk` |
| Linux, musl (Alpine 3.24 en nieuwer) | ARM64 | `openstentor-<version>-linux-musl-aarch64.tar.gz` | `openstentor-<version>-r0.aarch64.apk`, `openstentor-openrc-<version>-r0.aarch64.apk` |
| FreeBSD 14 | x86-64 | `openstentor-<version>-freebsd14-amd64.pkg` | |
| FreeBSD 14 | ARM64 | `openstentor-<version>-freebsd14-aarch64.pkg` | |
| FreeBSD 15 | x86-64 | `openstentor-<version>-freebsd15-amd64.pkg` | |
| OpenBSD, NetBSD, DragonFly | x86-64 | `openstentor-<version>-openbsd-x86_64.tar.gz` | `-netbsd-` en `-dragonfly-` in plaats van `-openbsd-` |

`<version>` heeft geen `v` ervoor. De archieven voor Linux bevatten een map `usr` die in de hoofdmap moet worden uitgepakt:
`sudo tar -xzf openstentor-<version>-linux-<processor>.tar.gz -C /`.

## Windows

Windows 10 en 11 zijn de enige Windows-versies waarvoor OpenStentor wordt gebouwd: Rust vraagt sinds 1.78 Windows 10, en het
programma is nooit op iets ouders geprobeerd.

Er zijn drie manieren om het te installeren, met hetzelfde uiterlijk en hetzelfde resultaat:

- **De `.msi`** (aanbevolen): open hem en volg de wizard. Die vraagt om de map en of er een snelkoppeling in het startmenu en op
  het bureaublad moet komen en de opdracht `openstentor` in nieuwe terminals, en biedt aan om OpenStentor aan het einde te openen.
  Hij spreekt de taal van Windows: Engels, Frans, Duits, Spaans, Italiaans, Nederlands, Russisch, Chinees (vereenvoudigd) en
  Deens. Een oudere versie, ook 0.1.0, wordt vervangen en Geïnstalleerde apps houdt één vermelding.
- **De `-windows-setup.exe`**: één bestand voor de drie processors. Het kiest de juiste MSI, toont dezelfde pagina's in dezelfde
  talen en installeert hem. Verwijderen doe je in Geïnstalleerde apps, net als de MSI, die daar de enige vermelding blijft.
  Het is ongeveer drie keer zo groot, omdat het alle drie bevat.

Twee andere hebben geen installatie nodig, voor een USB-stick of een computer waarop je niets mag installeren:

- **Het draagbare programma**, `openstentor-<version>-windows-<processor>-portable.exe`: één bestand, voor wie niets anders wil. Open het waar het staat. Het bewaart zijn instellingen, shows, opnamen en cache in een map `OpenStentor-data` naast zichzelf en schrijft niets naar `%APPDATA%`, `%LOCALAPPDATA%` of het register. Wat je verwijdert gaat naar de map `Trash` daarin, die je zelf leegt. Kan het daar niet schrijven (alleen-lezenschijf, Program Files), dan zegt het dat en gebruikt het de gebruikelijke mappen. Draait er al een andere kopie van OpenStentor, dan antwoordt die en zegt het draagbare programma dat: sluit eerst de andere af. Het kan niet met Windows starten, zijn meldingen komen onder de naam Windows PowerShell, en Windows blokkeert het zoals de andere bestanden, omdat het niet ondertekend is (zie hieronder).
- **De `.zip`**: pak hem ergens uit en open `OpenStentor.exe`; hij bevat ook het opdrachtregelprogramma, `bin\openstentor.exe`. Hij gebruikt `%APPDATA%\openstentor` zoals de MSI, tenzij er naast `OpenStentor.exe` een map `OpenStentor-data` staat: maak er een om ook hem draagbaar te maken, en het opdrachtregelprogramma volgt die.

Stille installaties, voor scripts en voor een vloot computers:

```
msiexec /i openstentor-<version>-windows-x86_64.msi /qn
msiexec /i openstentor-<version>-windows-x86_64.msi /qn DESKTOPSHORTCUT=1 STARTMENUSHORTCUT=0 ADDTOPATH=0 INSTALLFOLDER="D:\OpenStentor"
openstentor-<version>-windows-setup.exe /VERYSILENT /SUPPRESSMSGBOXES /TASKS="desktop,startmenu,path" /DIR="D:\OpenStentor"
msiexec /x openstentor-<version>-windows-x86_64.msi /qn
```

Als je OpenStentor verwijdert, gaan je shows, je geluiden en je instellingen nooit verloren: ze blijven in `%APPDATA%\openstentor`,
en de wizard zegt dat voordat hij iets verwijdert.

De bestanden zijn nog niet ondertekend: Windows toont "Windows heeft uw pc beveiligd"; kies "Meer
info" en daarna "Toch uitvoeren".

**MSIX.** De `.msixbundle` is het formaat van de Microsoft Store en van de knop "Installeren" van Windows 11. Hij wordt aan
niemand aangeboden voordat hij ondertekend is, want Windows weigert een pakket dat niet of door een vreemde is ondertekend.
Zodra er een certificaat is (secrets `MSIX_CERTIFICATE` en `MSIX_CERTIFICATE_PASSWORD`, variabelen `MSIX_IDENTITY_NAME`
en `MSIX_PUBLISHER`), wordt de bundel ondertekend en komt er een `.appinstaller` bij die de site aanbiedt; een dubbelklik erop
installeert de bundel en houdt hem bij. In de Store ondertekent Microsoft hem. Wat er verandert ten opzichte van de MSI:

| | MSI, setup, zip | MSIX |
|-|-----------------|------|
| Waar het programma staat | `C:\Program Files\OpenStentor` | `C:\Program Files\WindowsApps`, alleen-lezen |
| Shows, geluiden, bibliotheek | `%APPDATA%\openstentor` | `Documents\openstentor`, zodat ze bij het verwijderen van het pakket blijven |
| Instellingen en caches | `%APPDATA%`, `%LOCALAPPDATA%` | dezelfde mappen, maar privé voor het pakket en ermee verwijderd |
| Starten bij aanmelden | sleutel `Run` van het register | de opstarttaak van het pakket (Instellingen, Apps, Opstarten) |
| Opdracht `openstentor` | `PATH` | een uitvoeralias, zonder `PATH` te wijzigen |

De eerste keer dat de MSIX draait, kopieert hij de shows en de bibliotheek uit `%APPDATA%\openstentor` naar `Documents\openstentor`
en laat hij de originelen staan. Beide formaten kunnen naast elkaar worden geïnstalleerd; houd er één.

Voor het omzetten van geluiden is ffmpeg nodig: `winget install Gyan.FFmpeg`.

## macOS

Open de `.dmg` en sleep OpenStentor naar Programma’s. De app is nog niet genotariseerd: de eerste
keer weigert macOS hem te openen; ga naar Systeeminstellingen, Privacy en beveiliging en kies "Open
toch".

De niveaumeters luisteren naar de USB-audio van de console, dus macOS vraagt toegang tot de microfoon.
Er wordt niets opgenomen of verstuurd; weiger je de toegang, dan werkt alles behalve de meters. Voor het omzetten van geluiden is
ffmpeg nodig: `brew install ffmpeg`.

## FreeBSD

Neem de `.pkg` van je versie, 14 of 15: een pakket installeert alleen op de versie waarvoor het is gemaakt.

```
sudo pkg add ./openstentor-<version>-freebsd14-amd64.pkg
sudo pkg install libxkbcommon dejavu ffmpeg pipewire
```

Het maakt de groep `openstentor` aan. Om een console te bereiken laad je het stuurprogramma, word je lid van de groep en laat je de regel haar de console geven. Een console die wordt aangesloten krijgt de groep vanzelf; het script is voor de consoles die er al waren toen de machine startte:

```
sudo kldload hidraw
sudo sysrc -f /boot/loader.conf hidraw_load=YES
sudo pw groupmod openstentor -m "$USER"
sudo sysrc openstentor_hidraw_enable=YES
sudo service devd restart
sudo service openstentor_hidraw start
```

Log opnieuw in zodat de groep meetelt. Zegt OpenStentor dat het de console niet mag openen, dan staan dezelfde stappen op zijn pagina. Het venster heeft een lettertype, een X11- of Wayland-sessie en `libxkbcommon` nodig; geluiden omzetten vraagt om ffmpeg en voorbeluisteren om `pw-play`. De padopslag wordt gebruikt als je hem koppelt, bijvoorbeeld met `sudo mount -t msdosfs /dev/da0s1 /mnt`, of als je bureaublad dat doet; OpenStentor koppelt of formatteert nooit een schijf. Uitgeprobeerd in een virtuele machine, zonder console: [platforms.md](platforms.md#freebsd).

## OpenBSD, NetBSD en DragonFly

Pak het archief uit in de root, waardoor de bestanden in `/usr/local` komen: `sudo tar -xzf openstentor-<version>-openbsd-x86_64.tar.gz -C /`. Het venster heeft een lettertype, libxkbcommon en een X11-sessie nodig. Deze systemen openen de interface alleen met de gesimuleerde console (`openstentor --demo`): ze hebben geen toegang tot de console, en [platforms.md](platforms.md#openbsd-netbsd-and-dragonfly) zegt waarom. Uitgeprobeerd in een virtuele machine, zonder console.

## Linux

Doel: van download naar een verbonden console in twee minuten. Twee stappen:

1. installeer het pakket (korte weg hieronder);
2. sluit de console aan en start OpenStentor.

Voor de AppImage en de Flatpak is er een derde stap, zie [Bescherming tegen vastlopen](#freeze-protection).

De pakketten staan op de [releasepagina](https://github.com/BaptGosse/OpenStentor/releases). Fedora, Debian, Ubuntu en Arch
hebben ook een [repository](#repositories): voeg die één keer toe en het systeem werkt OpenStentor daarna samen met al het andere bij.
Elk bestand staat in `SHA256SUMS` en heeft een attestatie van de herkomst van de build:

```
sha256sum -c SHA256SUMS --ignore-missing
gh attestation verify <file> --repo BaptGosse/OpenStentor
```

## Repositories

Twee opdrachten per systeem; daarna houden `dnf upgrade`, `apt upgrade` of `pacman -Syu` OpenStentor up-to-date. De
repositories zijn ondertekend. De sleutel van het project heeft deze vingerafdruk, die je vergelijkt voordat je hem vertrouwt:

```
81F9713FF802032E525D7450016A27829811841F
```

De repository wordt gedeeld door de programma’s van BaptGosse: [BaptGosse/linux-packages](https://github.com/BaptGosse/linux-packages). Het pakket van dit programma
heet `openstentor`. De repositorybestanden zijn klein: het adres en de sleutel zitten in een pakket, `baptgosse-release`, dat
de opdrachten hieronder samen met de app installeren, zodat een latere wijziging van adres of sleutel je via een gewone
update bereikt. Hoe dit wordt gebouwd en gepubliceerd, staat in [repositories.md](repositories.md).

**Heb je voor de 0.2.0 de repository van OpenStentor toegevoegd**, dan hoef je niets te doen: je volgende gewone update zet de
computer over naar deze. `dnf` vraagt nog één keer of je de sleutel accepteert, het is dezelfde, omdat het per adres één antwoord onthoudt.
Op Debian en Arch houdt het pakket met het adres zijn naam, `openstentor-release`, en ook de sectie
`[openstentor]` van `pacman.conf` blijft zo heten.

### Fedora, Nobara, Bazzite en andere rpm-systemen (x86-64, ARM64)

```
sudo dnf config-manager addrepo --from-repofile=https://packages.baptgosse.eu/rpm/baptgosse.repo
sudo dnf install baptgosse-release openstentor
```

`dnf` toont de sleutel en de vingerafdruk de eerste keer en vraagt of je de sleutel wilt importeren: vergelijk hem met die hierboven.
Met dnf 4 (Fedora 40 en ouder) is de eerste opdracht
`sudo dnf config-manager --add-repo https://packages.baptgosse.eu/rpm/baptgosse.repo`.
Op Silverblue, Kinoite en Bazzite: `sudo curl -fsSLo /etc/yum.repos.d/baptgosse.repo https://packages.baptgosse.eu/rpm/baptgosse.repo && rpm-ostree install baptgosse-release openstentor`,
en start daarna opnieuw op.

De sleutel controleren zonder iets te installeren: `curl -fsSL https://packages.baptgosse.eu/rpm/baptgosse.asc | gpg --show-keys --fingerprint`.

Verwijderen: `sudo dnf remove openstentor baptgosse-release`. De sleutel blijft in de rpm-database; om ook die te verwijderen, zoek je hem
op met `rpm -qa gpg-pubkey --qf '%{NAME}-%{VERSION}-%{RELEASE} %{SUMMARY}\n'` en geef je de naam ervan aan `sudo rpm -e`.

### Debian, Ubuntu, Mint, Pop!_OS (amd64, arm64, armhf, riscv64, i386)

```
sudo curl -fsSL --create-dirs -o /etc/apt/keyrings/baptgosse.gpg https://packages.baptgosse.eu/deb/baptgosse.gpg -o /etc/apt/sources.list.d/baptgosse.sources https://packages.baptgosse.eu/deb/baptgosse.sources
sudo apt update && sudo apt install baptgosse-release openstentor
```

De sleutel geldt alleen voor deze repository (`Signed-By` in het `.sources`-bestand), nooit via `apt-key`. `curl` installeer je met
`sudo apt install curl` als het ontbreekt. De sleutel controleren: `gpg --show-keys --fingerprint /etc/apt/keyrings/baptgosse.gpg`.

Verwijderen: `sudo apt purge openstentor baptgosse-release`. Als `baptgosse-release` nooit is geïnstalleerd, voer dan ook
`sudo rm /etc/apt/sources.list.d/baptgosse.sources /etc/apt/keyrings/baptgosse.gpg` uit.

### Arch, Manjaro, EndeavourOS (x86-64, ARM64)

```
curl -fsSL https://packages.baptgosse.eu/arch/baptgosse.asc | sudo pacman-key --add - && sudo pacman-key --lsign-key 81F9713FF802032E525D7450016A27829811841F && sudo pacman -U https://packages.baptgosse.eu/arch/baptgosse-release.pkg.tar.zst
printf '\n[baptgosse]\nInclude = /etc/pacman.d/baptgosse-mirrorlist\n' | sudo tee -a /etc/pacman.conf >/dev/null && sudo pacman -Syu openstentor
```

De eerste opdracht vertrouwt alleen de sleutel met de vingerafdruk die je opgeeft: ze mislukt als de gedownloade sleutel een andere is.
`pacman.conf` kan niet door een pakket worden gewijzigd, dus het verwijst alleen naar `/etc/pacman.d/baptgosse-mirrorlist`, een bestand
dat `baptgosse-release` beheert en bijwerkt.

Verwijderen: `sudo pacman -Rns openstentor baptgosse-release`, verwijder de twee regels `[baptgosse]` uit
`/etc/pacman.conf` en voer dan `sudo pacman-key --delete 81F9713FF802032E525D7450016A27829811841F` uit.

### openSUSE Leap 16.0, Tumbleweed (x86-64, ARM64)

```
sudo zypper addrepo https://packages.baptgosse.eu/rpm-suse/baptgosse.repo
sudo zypper install baptgosse-release openstentor
```

`zypper` toont de eerste keer de sleutel met zijn vingerafdruk en vraagt of je hem vertrouwt: vergelijk hem met die hierboven.
De sleutel controleren zonder iets te installeren: `curl -fsSL https://packages.baptgosse.eu/rpm-suse/baptgosse.asc | gpg --show-keys --fingerprint`.

Verwijderen: `sudo zypper remove openstentor baptgosse-release`.

### AlmaLinux, Rocky Linux, CentOS Stream, RHEL 10 (x86-64, ARM64)

```
sudo dnf config-manager --add-repo https://packages.baptgosse.eu/rpm-el10/baptgosse.repo
sudo dnf install baptgosse-release openstentor
```

Kent `dnf` de opdracht `config-manager` niet, voer dan eerst `sudo dnf install dnf-plugins-core` uit. Daarna vraagt `dnf` of de sleutel
mag worden geïmporteerd: vergelijk zijn vingerafdruk met die hierboven. ffmpeg, dat de geluiden omzet, komt uit EPEL:
`sudo dnf install epel-release` vóór de tweede opdracht. De sleutel controleren zonder iets te installeren: `curl -fsSL https://packages.baptgosse.eu/rpm-el10/baptgosse.asc | gpg --show-keys --fingerprint`.

Verwijderen: `sudo dnf remove openstentor baptgosse-release`.

### Andere distributies

AppImage, archieven, Nix en Flatpak: zie de volgende paragrafen.

## Je distributie

Eén pakket bedient een hele familie: Ubuntu, Zorin OS en Pop!_OS nemen dezelfde deb, AlmaLinux en Rocky Linux dezelfde rpm. De [downloadpagina](https://openstentor.baptgosse.eu/downloads/) vindt je distributie op naam en geeft het bestand en het commando van haar familie; deze tabel is dezelfde lijst. „Gebaseerd op” is de oudste basis waarop het bestand zich laat installeren: de deb heeft glibc 2.35 nodig (Debian 12, Ubuntu 22.04), de rpm van Fedora is gebouwd op Fedora 44, die van RHEL op RHEL 10, die van openSUSE op Leap 16.0. Een oudere basis kan het bestand niet installeren, en de AppImage heeft dezelfde glibc nodig: gebruik de Flatpak, met zijn beperkingen, of bouw vanuit de broncode.

<!-- distributions -->
| Distributie | Pakket | Het bestand installeren | Gebaseerd op |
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

Op Bazzite, Silverblue, Kinoite, Bluefin en Aurora legt het commando het pakket er met `rpm-ostree` overheen: herstart om het te gebruiken. Op openSUSE MicroOS, Aeon en Kalpa komt het bestand in de volgende snapshot en moet het systeem herstarten. Op SteamOS zijn de systeemmappen alleen-lezen en wist een update van SteamOS wat daar is gezet: gebruik de AppImage vanuit je thuismap. De udev-regel en de bescherming tegen vastlopen hebben het systeem nodig en zijn daar niet geprobeerd.

Geprobeerd in een container, zonder mengpaneel: openSUSE Leap en Tumbleweed (zypper), AlmaLinux, Rocky Linux en CentOS Stream (dnf), Alpine (apk), NixOS (een virtuele machine) en de Flatpak (zijn eigen sandbox). Elke proef installeert het bestand, voert `openstentor --version` uit, opent elke pagina met het gesimuleerde mengpaneel zonder grafische kaart, werkt bij vanaf de vorige versie als die hetzelfde soort bestand heeft, en verwijdert het weer. Niet geprobeerd: RHEL zelf, postmarketOS, openSUSE MicroOS, SteamOS en de systemen die het pakket van een ander gebruiken.

### openSUSE (Tumbleweed, Leap, MicroOS)

De rpm `openstentor-<version>-1.suse.<processor>.rpm` is gebouwd op Leap 16.0 en installeert ook op Tumbleweed. `sudo zypper install --allow-unsigned-rpm ./<file>` installeert hem met wat hij nodig heeft: `pipewire-tools`, `udisks2`, `xdg-utils`, een bestandsdialoog (`zenity` of `kdialog`) en een `ffmpeg` (de `ffmpeg-7` van de systeembronnen, of die van Packman). De optie is nodig omdat het pakket nog niet is ondertekend. Bijwerken doe je door het volgende bestand op dezelfde manier te installeren: de bewaker wordt niet herstart. Verwijderen: `sudo zypper remove openstentor`. Op MicroOS: `sudo transactional-update pkg install --allow-unsigned-rpm ./<file>`, daarna herstarten (niet geprobeerd).

### RHEL 10, AlmaLinux, Rocky Linux, CentOS Stream

De rpm `openstentor-<version>-1.el10.<processor>.rpm` is gebouwd op AlmaLinux 10, met de bibliotheken van RHEL 10. RHEL levert geen ffmpeg, dat de geluiden omzet: het komt uit EPEL (`sudo dnf install epel-release`, daarna `sudo dnf install ffmpeg-free`) of uit RPM Fusion, dus het pakket beveelt het alleen aan, en zonder werkt alles behalve het omzetten van geluiden en opnames. Installeren: `sudo dnf install ./<file>`; verwijderen: `sudo dnf remove openstentor`. RHEL 9 en ouder (glibc 2.34) kunnen het bestand niet draaien: gebruik de Flatpak of bouw vanuit de broncode. RHEL zelf is niet geprobeerd: het vraagt een abonnement, en het bestand is gebouwd met dezelfde bronnen en bibliotheken als dat van AlmaLinux.

### Alpine en postmarketOS

Twee apk-pakketten per processor, gemaakt van het musl-archief zonder opnieuw te compileren: `openstentor` en `openstentor-openrc`, de dienst van de bescherming tegen vastlopen, die met OpenRC wordt geïnstalleerd. Zolang de ondertekende repository er niet is: `sudo apk add --allow-untrusted ./openstentor-<version>-r0.x86_64.apk ./openstentor-openrc-<version>-r0.x86_64.apk`. Ze brengen `ffmpeg`, `pipewire-tools`, `udisks2`, `xdg-utils` en `zenity` mee. Start de bewaker met `sudo rc-update add openstentor-guard default && sudo rc-service openstentor-guard start`: voor elk aangesloten mengpaneel draait een bewaker, en de dienst stoppen laat ze draaien tot het mengpaneel wordt losgekoppeld. De udev-regel geeft de gebruiker achter het scherm toegang tot het mengpaneel met udev (eudev) en elogind; met alleen mdev kan alleen root het openen. Verwijderen: `sudo apk del openstentor-openrc openstentor`. postmarketOS neemt dezelfde pakketten; niet geprobeerd, de proef draait in Alpine.

### Void, Gentoo, Slackware, Snap

**Void Linux.** `openstentor-<version>_1.<processor>.xbps` (`x86_64` of `aarch64`, en `-musl` voor de musl-variant), gemaakt van het archief van dezelfde libc: `xbps-rindex -a ./openstentor-<version>_1.x86_64.xbps && sudo xbps-install --repository=. openstentor`. Het brengt `ffmpeg`, `pipewire`, `udisks2`, `xdg-utils` en `zenity` mee, en een runit-dienst voor de bewaker: `sudo ln -s /etc/sv/openstentor-guard /var/service/`. `packaging/linux/void/srcpkgs/openstentor/template` is de sjabloon voor void-packages, nog niet gebouwd. De xbps-pakketten zijn geprobeerd in een container, zonder mengpaneel.

**Gentoo.** De overlay is de map `packaging/gentoo`: `media-sound/openstentor` bouwt uit de broncode met de meegeleverde crates (Rust 1.92), `media-sound/openstentor-bin` neemt het archief van de versie. Zet de map waar Portage een overlay leest, maak de `Manifest` met `pkgdev manifest` zodra de versie is gepubliceerd, en dan `sudo emerge media-sound/openstentor-bin`. Met OpenRC start je de bewaker met `rc-update add openstentor-guard default`. Niet geprobeerd: het vraagt de Portage-boom.

**Slackware.** `openstentor-<version>-x86_64-1_bg.txz`, gemaakt door `packaging/slackware/openstentor.SlackBuild` uit het glibc-archief. Het is voor Slackware -current: het programma heeft glibc 2.35 nodig en Slackware 15.0 heeft 2.33. `sudo upgradepkg --install-new ./<file>`, en start daarna `/etc/rc.d/rc.openstentor-guard` vanuit `rc.local`. Alleen het installeren, bijwerken en verwijderen zijn geprobeerd, in een basisimage zonder bureaublad, en het programma is daar niet gestart.

**Snap.** `snap/snapcraft.yaml` bouwt `openstentor_<version>_<arch>.snap`: `sudo snap install --dangerous ./<file>`, en verbind daarna met de hand `sudo snap connect openstentor:raw-usb`, anders blijft het mengpaneel onbereikbaar. De bewaker en de opslag van het mengpaneel werken niet in een snap. Publiceren in de Snap Store vraagt een account en is aan de maintainer.

**GNU Guix en Solus** hebben geen pakket: beide bouwen uit de broncode in hun eigen repository, met hun eigen Rust, en de AppImage, de Flatpak en het archief draaien er al.

## Korte weg per distributie

Met de tabel installeer je één bestand dat je hebt gedownload; het werkt zichzelf niet bij. Kies liever de repositories hierboven als je systeem er een heeft.

| Distributie | Opdracht |
|--------------|---------|
| Fedora, Nobara, Bazzite (RPM) | `sudo dnf install ./openstentor-<version>-1.fc44.x86_64.rpm` |
| Fedora Silverblue, Kinoite, Bazzite | `rpm-ostree install ./openstentor-<version>-1.fc44.x86_64.rpm`, en daarna opnieuw opstarten |
| openSUSE Tumbleweed, Leap | `sudo zypper install --allow-unsigned-rpm ./openstentor-<version>-1.suse.x86_64.rpm` |
| AlmaLinux, Rocky Linux, RHEL, CentOS Stream 10 | `sudo dnf install ./openstentor-<version>-1.el10.x86_64.rpm` |
| Debian, Ubuntu, Mint, Pop!_OS | `sudo apt install ./openstentor_<version>_amd64.deb` (`arm64` op ARM) |
| Arch, Manjaro, EndeavourOS | `sudo pacman -U ./openstentor-<version>-1-x86_64.pkg.tar.zst` (`aarch64` op ARM) |
| NixOS | zie [Nix](#nix) |
| Elke andere distributie | AppImage: `chmod +x OpenStentor-<version>-x86_64.AppImage && ./OpenStentor-<version>-x86_64.AppImage` |
| Alpine, postmarketOS | `sudo apk add --allow-untrusted ./openstentor-<version>-r0.x86_64.apk ./openstentor-openrc-<version>-r0.x86_64.apk` |
| Onveranderlijk (immutable) of alleen sandbox | Flatpak, met beperkingen: zie [Flatpak](#flatpak) |

De RPM en de deb halen de benodigde hulpprogramma’s zelf binnen. Voor de AppImage, de Flatpak en Nix
(buiten NixOS) moeten de hieronder genoemde hulpprogramma’s op de host staan.

De app spreekt negen talen. Het Chinees heeft op het systeem een lettertype met de Han-tekens nodig: de meeste bureaubladen hebben er al een, en de pakketten stellen het alleen voor. Zonder zo’n lettertype kunnen de Chinese tekens als lege vierkantjes verschijnen: installeer er een, bijvoorbeeld Noto Sans CJK.

## Vanaf een versie met de vroegere naam

De app heette OpenCaster vóór de eerste openbare versie. <!-- FORMER name -->

1. Installeer OpenStentor. De rpm-, deb- en Arch-pakketten ervan verwijderen zelf een pakket met de vroegere naam; op
   Windows vervangt de nieuwe `.msi` de oude. Op macOS gooi je de oude app in de prullenmand.
2. Als de oude versie met de hand is geïnstalleerd, voer dan `packaging/linux/remove-former.sh` uit vanuit de
   bronmap, één keer met `sudo` voor de bestanden van het hele systeem en één keer zonder voor die in je thuismap. Het toont de
   lijst en vraagt om bevestiging. Beide versies mogen intussen naast elkaar staan: twee bewakers die dezelfde console lezen, doen geen kwaad.
3. Haal de console los en sluit hem opnieuw aan, wanneer je hem niet nodig hebt: de oude bewaker stopt dan. Stop hem niet
   terwijl de console is aangesloten.

Bij de eerste start kopieert OpenStentor de shows, instellingen en status van de oude versie en laat de originelen
staan waar ze zijn. Het opent shows, boards en stemvoorinstellingen die door de oude versie zijn opgeslagen. Een kernelparameter die door de oude helper is ingesteld,
blijft werken: `openstentor-protect` herkent hem. Twee dingen worden niet overgenomen: "Starten bij het inloggen", dat je
opnieuw aanzet bij de instellingen (Instellingen), en de microfoonbronnen die op de pagina Computer zijn gemaakt; die blijven werken, maar staan niet meer
in de lijst (bestanden `60-*.conf` in `~/.config/pipewire/pipewire.conf.d`, met de hand te verwijderen).

## Hulpprogramma’s tijdens het draaien

OpenStentor roept deze programma’s aan; de native pakketten hangen ervan af.

| Hulpprogramma | Pakket (Fedora / Debian / Arch) | Waarvoor |
|------|----------------------------------|----------|
| `ffmpeg` | ffmpeg-free of ffmpeg / ffmpeg / ffmpeg | opnames en padgeluiden omzetten |
| `pw-dump`, `pw-record`, `pw-play` | pipewire-utils / pipewire-bin / pipewire | audioapparaten en niveaumeters van de console |
| `udisksctl` | udisks2 / udisks2 / udisks2 | de opslag van de console aankoppelen |
| `zenity` of `kdialog` | zenity of kdialog | bestandsdialogen |
| `xdg-open` | xdg-utils | links en mappen openen |

## Toegang tot de console (udev)

De pakketten installeren `70-openstentor.rules`, dat het `hidraw`-knooppunt van de console de tag `uaccess` geeft, zodat
de ingelogde gebruiker het kan openen zonder root te zijn. Het pakket past de regel meteen toe, ook op een console
die al is aangesloten. Voor de AppImage en de Flatpak installeer je de regel één keer met de hand:

```
sudo install -Dm644 70-openstentor.rules /etc/udev/rules.d/70-openstentor.rules
sudo udevadm control --reload-rules
```

(het bestand staat in `packaging/linux/` van de broncode en onder `share/openstentor/udev/` in de Flatpak).

## Bescherming tegen vastlopen

Zodra een programma met de console heeft gepraat, meldt de console elke wijziging aan de computer en wacht hij
tot de melding is gelezen. Als niets zijn besturingsinterface nog leest, wacht hij eindeloos: faders en
knoppen reageren niet meer tot hij opnieuw wordt gestart. Er moet dus iets blijven lezen.

### De bewaker

De pakketten installeren hem en er hoeft niets te worden ingesteld: geen opdracht, geen herstart, geen opstartparameter.

1. `openstentor-guard` is een klein programma dat één ding doet: het leest de besturingsinterface van één
   console en gooit alles weg. Het schrijft er nooit naar.
2. Een udev-regel start het als service zodra een RØDE-console wordt aangesloten, wat het model en de USB-modus
   ook zijn: `openstentor-guard@hidraw12.service`, één per console.
3. Linux geeft elk programma een eigen kopie van wat de console verstuurt, dus de bewaker neemt niets weg van
   OpenStentor. Tussen twee meldingen slaapt hij, zonder timer.
4. Hij draait zonder enige rechten van root: geen netwerk, één apparaat, alleen-lezen.
5. Voordat OpenStentor een console opent, controleert het dat een bewaker naar precies die console luistert, of dat de
   kernel dat doet (zie hieronder). Anders opent het hem niet en zegt het wat je moet doen.
6. De bewaker stopt wanneer de console wordt losgekoppeld, en nooit eerder: een update start hem niet opnieuw, en
   het verwijderen van het pakket stopt hem niet.

Waar het op steunt, moment voor moment: [docs/architecture/freeze-guard.md](architecture/freeze-guard.md).

Om het te controleren:

```
openstentor info                                  # Protection:  active (the guard is listening to the console)
systemctl list-units 'openstentor-guard@*'        # één regel per console, active (running)
```

Om hem te verwijderen, verwijder je het pakket en haal je de console één keer los. Om het pakket te houden zonder de bewaker:
`sudo systemctl mask openstentor-guard@.service`, en haal dan de console los en sluit hem opnieuw aan. Stop
de service niet terwijl de console is aangesloten: als een programma met de console heeft gepraat, loopt hij vast bij de
eerstvolgende wijziging.

| Geïnstalleerd via | Bewaker |
|----------------|-------|
| rpm, deb, Arch | ja, ook voor een console die al is aangesloten |
| NixOS-module | ja (`freezeProtection`) |
| archief `openstentor-<version>-linux-<arch>.tar.gz` | `sudo tar -xzf openstentor-*-linux-*.tar.gz -C /`, en daarna `sudo /usr/libexec/openstentor/openstentor-guard-reload` |
| broncode | `just install`, en `just uninstall` om hem te verwijderen |
| apk (Alpine, postmarketOS) | met OpenRC: `rc-update add openstentor-guard default` (zie boven) |
| AppImage, Flatpak | nee: ze kunnen geen service installeren. Installeer het archief hierboven ernaast, of stel de kernelparameter in |

### Zonder systemd

udev kan geen programma starten dat blijft draaien, dus je servicemanager moet de bewaker starten. Het eenvoudigst is de
kernelparameter hieronder. Of neem de bewaker uit het archief en laat dit script draaien als service die
opnieuw wordt gestart als hij stopt, bijvoorbeeld als `/etc/sv/openstentor-guard/run` met runit, of met
`supervisor=supervise-daemon` en `respawn_delay=2` met OpenRC:

```sh
#!/bin/sh
# Bewaakt de eerste RØDE-console die wordt gevonden.
for uevent in /sys/class/hidraw/hidraw*/device/uevent; do
    grep -qs '^HID_ID=0003:000019F7:' "$uevent" || continue
    node=${uevent#/sys/class/hidraw/}
    exec /usr/libexec/openstentor/openstentor-guard "/dev/${node%%/*}"
done
sleep 2
```

OpenStentor herkent die bewaker zoals de andere. Niemand heeft het nog op deze systemen geprobeerd.

### Kernelparameter

De kernel kan de console zelf lezen. Daarvoor zijn een opstartparameter en een herstart nodig. Voor een Pro II:

```
usbhid.quirks=0x19f7:0x0094:0x00000400,0x19f7:0x0037:0x00000400,0x19f7:0x0092:0x00000400,0x19f7:0x0078:0x00000400
```

voor een Duo:

```
usbhid.quirks=0x19f7:0x0095:0x00000400,0x19f7:0x0050:0x00000400,0x19f7:0x0093:0x00000400,0x19f7:0x0079:0x00000400
```

en voor allebei op één computer, die de plaatsen delen, met twee USB-modi elk:

```
usbhid.quirks=0x19f7:0x0094:0x00000400,0x19f7:0x0095:0x00000400,0x19f7:0x0037:0x00000400,0x19f7:0x0050:0x00000400
```

Het instellen van de parameter vervangt alles wat er stond: gebruik nooit de regel van één model op een computer die beide heeft. De
bewaker dekt elke modus van elke console.

De kernel neemt **in totaal vier items**, alle apparaten samen. De rest negeert hij, en waar `usbhid` een
module is (Debian, Ubuntu) voorkomt een langere lijst dat het stuurprogramma start: USB-toetsenborden en -muizen werken dan
niet meer, met of zonder bewaker. Eerdere versies van deze pagina gaven zeven tot veertien items: als je
die hebt gekopieerd, voer dan de helper hieronder uit voordat je opnieuw opstart. OpenStentor waarschuwt voor zo’n lijst. Een tweede `usbhid.quirks` overschrijft de eerste: houd er één.

De vier id’s zijn de normale USB-modi van het model. De tweede USB-poort, die geen opdrachten aanneemt, en de
modus van een firmware-update zijn weggelaten.

**Geen enkel pakket wijzigt opstartparameters.** Dat doe je zelf, met de console aangesloten en een helper die eerst zijn
plan toont:

```
sudo /usr/libexec/openstentor/openstentor-protect            # toon het plan, wijzig niets
sudo /usr/libexec/openstentor/openstentor-protect apply      # toon het plan, vraag, voer uit
sudo /usr/libexec/openstentor/openstentor-protect undo       # verwijder alleen onze items
```

Hij laat de items van je andere apparaten staan en geeft de console de overgebleven plaatsen, met zijn huidige USB-id
eerst. Een Pro II en een Duo delen ze, ook wanneer een van beide is losgekoppeld. Bij vier andere items is er geen plaats voor de console, en dat meldt hij: gebruik de bewaker.

Hij herkent rpm-ostree, grubby, GRUB (`/etc/default/grub`) en systemd-boot (`/etc/kernel/cmdline`),
doet niets als het al is toegepast, verwijdert nooit een bestand (van bewerkte bestanden komt een kopie `.openstentor.bak`),
en vraagt om bevestiging voordat hij iets doet (`--yes` om de vraag over te slaan, `--method` om een detectie af te dwingen, `--console
pro-ii` of `--console duo` wanneer de console niet is aangesloten). Start daarna opnieuw op: de kernel leest de
parameter alleen tijdens het opstarten, en niets past hem eerder toe. `openstentor info` meldt of de
bescherming actief is en waarschuwt als de volgende herstart hem zou kwijtraken. Het script staat ook in de
bronmap (`packaging/linux/openstentor-protect`), voor de AppImage, de Flatpak en handmatige installaties.

Parameter en bewaker kunnen samen worden gebruikt. Als je de bewaker hebt, kun je de parameter met
`undo` weghalen.

## Nix

```
nix run github:BaptGosse/OpenStentor          # uitproberen
nix develop github:BaptGosse/OpenStentor      # ontwikkelomgeving
```

Op NixOS voeg je de flake toe als input en schakel je de module in. Die installeert het pakket, de udev-regels en
de bewaker tegen vastlopen (schakel dat uit met `freezeProtection = false`). `kernelParameter = true` voegt de kernelparameter
toe, voor een Pro II, voor een Duo met `console = "duo"` of voor beide met `console = "both"`; items van andere apparaten komen dan in
`otherQuirks`, niet in een tweede `usbhid.quirks`:

```nix
{
  imports = [ openstentor.nixosModules.default ];
  programs.openstentor.enable = true;
}
```

De flake is vergrendeld: `flake.lock` legt de versie van nixpkgs vast. De workflow Builds bouwt hem op x86-64 en ARM64, start hem, opent elke pagina, installeert en verwijdert hem via een profiel, en start een virtuele NixOS-machine met de module aan, waarin het programma, de udev-regel en de unit van de bewaker worden gezocht.

## Flatpak

De bundel `OpenStentor-<version>-<processor>.flatpak` zit in elke versie: `flatpak install --user ./OpenStentor-<version>-x86_64.flatpak` (de runtime komt van Flathub). Hij wordt offline gebouwd uit `Cargo.lock` met het manifest `packaging/linux/flatpak/io.github.baptgosse.OpenStentor.yml`. Indienen bij Flathub is aan de maintainer: `packaging/linux/flatpak/flathub-manifest.sh` maakt het manifest, met het bronarchief van de versie, en de lijst met crates om af te geven.

Wat de sandbox krijgt, en niets anders: `--device=all` (de enige weg naar `/dev/hidraw*`, en het maakt alle apparaten zichtbaar), het venster (Wayland of X11 en de grafische kaart), de PipeWire-socket, alleen-lezen weergaven van `/run/openstentor-guard` en `/sys/module/usbhid`, en de diensten voor meldingen en het systeemvak. Hij heeft geen toegang tot je bestanden, tot usb-schijven of tot de systeembus: `flatpak override --user --filesystem=<folder>` geeft hem een map.

Wat erin niet werkt: de sandbox kan noch de udev-regel noch de bescherming tegen vastlopen installeren (doe beide op de host, zie boven, en start de Flatpak daarna opnieuw), en de runtime heeft geen `pw-dump`, `pw-record`, `pw-play`, `udisksctl`, `ffmpeg`, `zenity` of `kdialog`. De audioapparaten van het mengpaneel, opnemen en afspelen, de overdrachten van de SD-kaart en het padgeheugen, het omzetten van geluiden en de bestandsdialogen zijn niet beschikbaar. Kies liever een native pakket of de AppImage als het kan. De bundel is geprobeerd in een Flatpak-sandbox, zonder mengpaneel.

## Bouwen vanuit de broncode

Rust 1.92 of nieuwer, plus de ontwikkelbestanden van fontconfig en xkbcommon:

```
cargo build --release --locked -p openstentor -p openstentor-device
packaging/linux/stage.sh target/release/openstentor "$PWD/stage" /usr   # optioneel, legt de bestanden neer
```

Het releaseprofiel gebruikt fat LTO, één codegen-eenheid en gestripte symbolen: het linken
duurt van enkele minuten tot een half uur en vraagt ongeveer 7 GB vrij geheugen. Voor snelle lokale builds gebruik je
`cargo build -p openstentor`.

## Bijwerken

Een pakket uit onze repository wordt samen met het systeem bijgewerkt. Met Nix werk je de flake bij (`nix flake update`) en bouw je opnieuw. Een bestand dat je met de hand hebt geïnstalleerd (rpm, deb, Flatpak, AppImage, archief, installatieprogramma voor Windows of macOS) niet: installeer de volgende versie eroverheen. Je shows en voorkeuren blijven staan.

OpenStentor kan je zeggen dat er een nieuwe versie is. Bij Instellingen, Info vraagt **Zoeken naar een nieuwe versie** één keer na en geeft het resultaat in één zin: je hebt de nieuwste versie, er is een versie uit, of waarom zoeken niet lukte. **Eén keer per dag zoeken** staat uit tot je het aanzet. Een zoekopdracht is één gewoon verzoek naar `openstentor.baptgosse.eu`, om een bestand van enkele bytes dat de laatste release noemt (`https://openstentor.baptgosse.eu/version.json`). Het draagt de naam `OpenStentor` en verder niets: geen versie, geen systeem, geen identificatie. Er wordt niets gedownload of geïnstalleerd.

Met de schakelaar aan zoekt de toepassing hooguit één keer per dag, een minuut of langer na het starten, nooit tijdens een opname, en zegt alleen iets als er een nieuwe versie is: één rustige regel, één keer per versie, die “Niet nu” verbergt. Komt OpenStentor uit onze repository (dnf, zypper, apt of pacman), dan zegt de regel dat de pakketbeheerder de nieuwe versie brengt; anders, ook bij Nix, opent ze de downloadpagina. Zonder venster toont `openstentor check-update` (of `openstentor --check-update`) het resultaat en eindigt met 0, of er nu iets nieuws is of niet, en alleen met een fout als zoeken niet lukte. De Flatpak heeft geen toegang tot het netwerk en kan dus niet zoeken: de nieuwste versie staat op de downloadpagina.

## Verwijderen

Gebruik je pakketbeheerder (`dnf remove openstentor`, `apt remove openstentor`, `pacman -R openstentor`, `zypper remove openstentor`, `apk del openstentor-openrc openstentor`, `pkg delete openstentor` op FreeBSD). De archieven van de andere BSD’s hebben geen verwijderprogramma: verwijder de bestanden die `tar -tzf` toont.
De bewaker van een aangesloten console blijft draaien tot je de console loskoppelt, zodat de console niet
vastloopt. Als je de kernelparameter hebt ingesteld, voer dan `openstentor-protect undo` uit voordat je het pakket verwijdert, of
daarna vanuit de bronmap. Voorkeuren en shows blijven staan in `~/.config/openstentor` en
`~/.local/share/openstentor`; verwijder ze met de hand als je dat wilt.
