# Installer OpenStentor

**Dette er en betaversion (0.5.0).** Pakkerne er udgivet, men kun lidt er bekræftet på en rigtig konsol, og filerne til Windows, macOS og BSD er kun blevet åbnet på testmaskiner, uden konsol. Brug den ikke for første gang under en live-udsendelse, og gem først dine indstillinger. Den korteste vej er arkivet til rpm, deb eller Arch, som er beskrevet længere nede: OpenStentor opdateres så sammen med systemet. Alle filer ligger også på [siden med versioner](https://github.com/BaptGosse/OpenStentor/releases).

[Windows](#windows), [macOS](#macos), [FreeBSD](#freebsd), [OpenBSD, NetBSD og DragonFly](#openbsd-netbsd-and-dragonfly) eller Linux længere nede. Hvad der virker på hvert system, står i
[platforms.md](platforms.md).

## Filnavne

Hver udgivelse har én fil pr. system og processor. Navnene skifter aldrig form, så en downloadknap kan
udregnes ud fra system og processor:

| System | Processor | Foretrukken fil | Andre filer |
|--------|-----------|-----------------|-------------|
| Windows 10, 11 | x86-64 | `openstentor-<version>-windows-x86_64.msi` | `openstentor-<version>-windows-setup.exe`, enhver processor; `openstentor-<version>-windows-x86_64-portable.exe` og `openstentor-<version>-windows-x86_64.zip`, intet at installere |
| Windows 11 | ARM64 | `openstentor-<version>-windows-aarch64.msi` | den samme `-windows-setup.exe`; `-windows-aarch64-portable.exe` og `-windows-aarch64.zip` |
| Windows 10 | 32-bit x86 | `openstentor-<version>-windows-i686.msi` | den samme `-windows-setup.exe`; `-windows-i686-portable.exe` og `-windows-i686.zip` |
| Windows 10, 11 | alle tre | `openstentor-<version>-windows.msixbundle`, først når den er signeret | `openstentor-<version>-windows.appinstaller` ved siden af |
| macOS 12 og nyere | Apple silicon og Intel | `openstentor-<version>-macos-universal.dmg` | |
| Linux, glibc 2.35 og nyere | x86-64 | `OpenStentor-<version>-x86_64.AppImage` | `openstentor_<version>_amd64.deb`, `openstentor-<version>-1.fc44.x86_64.rpm`, `openstentor-<version>-1.el10.x86_64.rpm`, `openstentor-<version>-1.suse.x86_64.rpm`, `openstentor-<version>-linux-x86_64.tar.gz`, `openstentor-<version>-1-x86_64.pkg.tar.zst`, `OpenStentor-<version>-x86_64.flatpak`, `openstentor_<version>_amd64.snap`, `openstentor-<version>_1.x86_64.xbps`, `openstentor-<version>_1.x86_64-musl.xbps`, `openstentor-<version>-x86_64-1_bg.txz` |
| Linux, glibc 2.35 og nyere | ARM64 | `OpenStentor-<version>-aarch64.AppImage` | `openstentor_<version>_arm64.deb`, `openstentor-<version>-1.fc44.aarch64.rpm`, `openstentor-<version>-1.el10.aarch64.rpm`, `openstentor-<version>-1.suse.aarch64.rpm`, `openstentor-<version>-linux-aarch64.tar.gz`, `openstentor-<version>-1-aarch64.pkg.tar.zst`, `OpenStentor-<version>-aarch64.flatpak`, `openstentor_<version>_arm64.snap`, `openstentor-<version>_1.aarch64.xbps`, `openstentor-<version>_1.aarch64-musl.xbps` |
| Linux, glibc 2.35 og nyere | ARMv7 med hardware til flydende tal | `openstentor_<version>_armhf.deb` | `openstentor-<version>-linux-armv7.tar.gz` |
| Linux, glibc 2.35 og nyere | RISC-V 64 | `openstentor_<version>_riscv64.deb` | `openstentor-<version>-linux-riscv64.tar.gz` |
| Linux, glibc 2.35 og nyere | 32-bit x86 | `openstentor_<version>_i386.deb` | `openstentor-<version>-linux-i686.tar.gz` |
| Linux, musl (Alpine 3.24 og nyere) | x86-64 | `openstentor-<version>-linux-musl-x86_64.tar.gz` | `openstentor-<version>-r0.x86_64.apk`, `openstentor-openrc-<version>-r0.x86_64.apk` |
| Linux, musl (Alpine 3.24 og nyere) | ARM64 | `openstentor-<version>-linux-musl-aarch64.tar.gz` | `openstentor-<version>-r0.aarch64.apk`, `openstentor-openrc-<version>-r0.aarch64.apk` |
| FreeBSD 14 | x86-64 | `openstentor-<version>-freebsd14-amd64.pkg` | |
| FreeBSD 14 | ARM64 | `openstentor-<version>-freebsd14-aarch64.pkg` | |
| FreeBSD 15 | x86-64 | `openstentor-<version>-freebsd15-amd64.pkg` | |
| OpenBSD, NetBSD, DragonFly | x86-64 | `openstentor-<version>-openbsd-x86_64.tar.gz` | `-netbsd-` og `-dragonfly-` i stedet for `-openbsd-` |

`<version>` har intet foranstillet `v`. Linux-arkiverne indeholder en mappe, `usr`, som skal pakkes ud i roden:
`sudo tar -xzf openstentor-<version>-linux-<processor>.tar.gz -C /`.

## Windows

Windows 10 og 11 er de eneste Windows-versioner, OpenStentor bygges til: Rust kræver Windows 10 siden 1.78, og programmet er
aldrig prøvet på noget ældre.

Der er tre måder at installere det på, med samme udseende og samme resultat:

- **`.msi`-filen** (anbefalet): åbn den, og følg guiden. Den spørger om mappen og om, der skal lægges en genvej i Start-menuen og
  på skrivebordet og kommandoen `openstentor` i nye terminaler, og tilbyder til sidst at åbne OpenStentor.
  Den taler Windows’ sprog: engelsk, fransk, tysk, spansk, italiensk, nederlandsk, russisk, kinesisk (forenklet) og
  dansk. En ældre version, også 0.1.0, bliver erstattet, og Installerede apps beholder én post.
- **`-windows-setup.exe`**: én fil til de tre processorer. Den vælger den rigtige MSI, viser de samme sider på de samme
  sprog og installerer den. Den fjernes i Installerede apps, ligesom MSI-filen, som forbliver den eneste post.
  Den er cirka tre gange så stor, fordi den indeholder alle tre.

To andre kræver ingen installation, til en USB-nøgle eller en computer, hvor du ikke må installere noget:

- **Det bærbare program**, `openstentor-<version>-windows-<processor>-portable.exe`: én fil, til dig der ikke vil have andet. Åbn den, hvor den ligger. Den gemmer sine indstillinger, shows, optagelser og cache i en mappe `OpenStentor-data` ved siden af sig selv og skriver intet i `%APPDATA%`, `%LOCALAPPDATA%` eller registreringsdatabasen. Det, du sletter, havner i mappen `Trash` derinde, som du selv tømmer. Kan den ikke skrive der (skrivebeskyttet drev, Program Files), siger den det og bruger de sædvanlige mapper. Kører der allerede en anden kopi af OpenStentor, er det den, der svarer, og det bærbare program siger det: afslut den anden først. Den kan ikke starte med Windows, dens beskeder kommer under navnet Windows PowerShell, og Windows blokerer den som de andre filer, fordi den ikke er signeret (se nedenfor).
- **`.zip`-filen**: pak den ud, hvor du vil, og åbn `OpenStentor.exe`; den indeholder også kommandolinjeprogrammet, `bin\openstentor.exe`. Den bruger `%APPDATA%\openstentor` som MSI-filen, medmindre en mappe ved navn `OpenStentor-data` ligger ved siden af `OpenStentor.exe`: opret en for at gøre den bærbar også, og kommandolinjeprogrammet følger den.

Lydløse installationer, til scripts og til mange computere:

```
msiexec /i openstentor-<version>-windows-x86_64.msi /qn
msiexec /i openstentor-<version>-windows-x86_64.msi /qn DESKTOPSHORTCUT=1 STARTMENUSHORTCUT=0 ADDTOPATH=0 INSTALLFOLDER="D:\OpenStentor"
openstentor-<version>-windows-setup.exe /VERYSILENT /SUPPRESSMSGBOXES /TASKS="desktop,startmenu,path" /DIR="D:\OpenStentor"
msiexec /x openstentor-<version>-windows-x86_64.msi /qn
```

Når du fjerner OpenStentor, slettes dine shows, dine lyde og dine indstillinger aldrig: de bliver i `%APPDATA%\openstentor`,
og guiden siger det, før den fjerner noget.

Filerne er endnu ikke signeret: Windows viser »Windows protected your PC«; vælg »More
info« og derefter »Run anyway«.

**MSIX.** `.msixbundle` er formatet i Microsoft Store og i knappen »Installer« i Windows 11. Den
tilbydes ingen, før den er signeret, fordi Windows afviser en pakke, der er usigneret eller signeret af en fremmed.
Når der er et certifikat (hemmelighederne `MSIX_CERTIFICATE` og `MSIX_CERTIFICATE_PASSWORD`, variablerne `MSIX_IDENTITY_NAME`
og `MSIX_PUBLISHER`), bliver pakken signeret og får en `.appinstaller`, som webstedet serverer; et dobbeltklik på den
installerer pakken og holder den opdateret. I Store signerer Microsoft den. Det, der ændrer sig i forhold til MSI:

| | MSI, setup, zip | MSIX |
|-|-----------------|------|
| Hvor programmet ligger | `C:\Program Files\OpenStentor` | `C:\Program Files\WindowsApps`, skrivebeskyttet |
| Shows, lyde, bibliotek | `%APPDATA%\openstentor` | `Documents\openstentor`, så de bevares, når pakken fjernes |
| Indstillinger og caches | `%APPDATA%`, `%LOCALAPPDATA%` | de samme mapper, men private for pakken og fjernet sammen med den |
| Start ved login | nøglen `Run` i registreringsdatabasen | pakkens startopgave (Indstillinger, Apps, Start) |
| Kommandoen `openstentor` | `PATH` | et kørselsalias, uden ændring af `PATH` |

Første gang MSIX kører, kopierer den shows og bibliotek fra `%APPDATA%\openstentor` til `Documents\openstentor`
og lader originalerne blive, hvor de var. De to formater kan installeres side om side; behold ét.

Konvertering af lyde kræver ffmpeg: `winget install Gyan.FFmpeg`.

## macOS

Åbn `.dmg`-filen, og træk OpenStentor over i Programmer. Programmet er endnu ikke notariseret: første
gang nægter macOS at åbne det; gå til System Settings, Privacy and Security, og vælg »Open
Anyway«.

Niveaumålerne lytter til konsollens USB-lyd, så macOS spørger, om programmet må bruge mikrofonen.
Intet bliver optaget eller sendt; siger du nej, virker alt undtagen målerne. Konvertering af lyde kræver
ffmpeg: `brew install ffmpeg`.

## FreeBSD

Tag `.pkg` til din version, 14 eller 15: en pakke kan kun installeres på den version, den er lavet til.

```
sudo pkg add ./openstentor-<version>-freebsd14-amd64.pkg
sudo pkg install libxkbcommon dejavu ffmpeg pipewire
```

Den opretter gruppen `openstentor`. For at nå en konsol skal du indlæse driveren, blive medlem af gruppen og lade reglen give den konsollen. En konsol, der sluttes til, får gruppen af sig selv; scriptet er til dem, der allerede var der, da maskinen startede:

```
sudo kldload hidraw
sudo sysrc -f /boot/loader.conf hidraw_load=YES
sudo pw groupmod openstentor -m "$USER"
sudo sysrc openstentor_hidraw_enable=YES
sudo service devd restart
sudo service openstentor_hidraw start
```

Log ind igen, så gruppen tæller. Siger OpenStentor, at det ikke må åbne konsollen, står de samme trin på dets side. Vinduet har brug for en skrifttype, en X11- eller Wayland-session og `libxkbcommon`; konvertering af lyde kræver ffmpeg, og forhåndslytning kræver `pw-play`. Padlageret bruges, når du monterer det, for eksempel med `sudo mount -t msdosfs /dev/da0s1 /mnt`, eller når dit skrivebord gør det; OpenStentor monterer eller formaterer aldrig en disk. Prøvet i en virtuel maskine, uden konsol: [platforms.md](platforms.md#freebsd).

## OpenBSD, NetBSD og DragonFly

Pak arkivet ud i roden, så filerne havner i `/usr/local`: `sudo tar -xzf openstentor-<version>-openbsd-x86_64.tar.gz -C /`. Vinduet har brug for en skrifttype, libxkbcommon og en X11-session. Disse systemer åbner kun brugerfladen med den simulerede konsol (`openstentor --demo`): de har ingen adgang til konsollen, og [platforms.md](platforms.md#openbsd-netbsd-and-dragonfly) siger hvorfor. Prøvet i en virtuel maskine, uden konsol.

## Linux

Mål: fra download til en tilsluttet konsol på to minutter. To trin:

1. installer pakken (den korte vej står nedenfor);
2. sæt konsollen i, og start OpenStentor.

AppImage og Flatpak kræver et tredje trin, se [Beskyttelse mod, at konsollen fryser](#freeze-protection).

Pakkerne ligger på [siden med udgivelser](https://github.com/BaptGosse/OpenStentor/releases). Fedora, Debian, Ubuntu og Arch
har også et [arkiv](#repositories): tilføj det én gang, så opdaterer systemet OpenStentor sammen med alt det andet.
Hver fil står på listen `SHA256SUMS` og har en attestering af, hvordan den er bygget:

```
sha256sum -c SHA256SUMS --ignore-missing
gh attestation verify <file> --repo BaptGosse/OpenStentor
```

## Arkiver

To kommandoer pr. system, så holder `dnf upgrade`, `apt upgrade` eller `pacman -Syu` OpenStentor ajour. Arkiverne
er signerede. Projektets nøgle har dette fingeraftryk, som du skal sammenligne med, før du stoler på den:

```
81F9713FF802032E525D7450016A27829811841F
```

Arkivet deles af programmerne fra BaptGosse: [BaptGosse/linux-packages](https://github.com/BaptGosse/linux-packages). Pakken til dette program
hedder `openstentor`. Arkivfilerne er små: adressen og nøglen ligger i en pakke, `baptgosse-release`, som
kommandoerne herunder installerer sammen med programmet, så en senere ændring af adresse eller nøgle når dig med en
almindelig opdatering. Hvordan det bygges og udgives, står i [repositories.md](repositories.md).

**Hvis du tilføjede OpenStentors arkiv til 0.2.0**, skal du ikke gøre noget: din næste almindelige opdatering flytter
computeren til dette. `dnf` beder én gang til om at godkende nøglen, som er den samme, fordi det husker ét svar pr. adresse.
På Debian og Arch beholder pakken med adressen sit navn, `openstentor-release`, og det gør sektionen
`[openstentor]` i `pacman.conf` også.

### Fedora, Nobara, Bazzite og andre rpm-systemer (x86-64, ARM64)

```
sudo dnf config-manager addrepo --from-repofile=https://packages.baptgosse.eu/rpm/baptgosse.repo
sudo dnf install baptgosse-release openstentor
```

`dnf` viser nøglen og dens fingeraftryk første gang og beder om lov til at importere den: sammenlign den med den ovenfor.
På dnf 4 (Fedora 40 og ældre) er den første kommando
`sudo dnf config-manager --add-repo https://packages.baptgosse.eu/rpm/baptgosse.repo`.
På Silverblue, Kinoite og Bazzite er kommandoen `sudo curl -fsSLo /etc/yum.repos.d/baptgosse.repo https://packages.baptgosse.eu/rpm/baptgosse.repo && rpm-ostree install baptgosse-release openstentor`,
og genstart derefter.

Kontroller nøglen uden at installere noget: `curl -fsSL https://packages.baptgosse.eu/rpm/baptgosse.asc | gpg --show-keys --fingerprint`.

Fjern: `sudo dnf remove openstentor baptgosse-release`. Nøglen bliver i rpm-databasen; for at fjerne den også skal du finde den
med `rpm -qa gpg-pubkey --qf '%{NAME}-%{VERSION}-%{RELEASE} %{SUMMARY}\n'` og give dens navn til `sudo rpm -e`.

### Debian, Ubuntu, Mint, Pop!_OS (amd64, arm64, armhf, riscv64, i386)

```
sudo curl -fsSL --create-dirs -o /etc/apt/keyrings/baptgosse.gpg https://packages.baptgosse.eu/deb/baptgosse.gpg -o /etc/apt/sources.list.d/baptgosse.sources https://packages.baptgosse.eu/deb/baptgosse.sources
sudo apt update && sudo apt install baptgosse-release openstentor
```

Nøglen bruges kun til dette arkiv (`Signed-By` i `.sources`-filen), aldrig `apt-key`. `curl` fås med
`sudo apt install curl`, hvis det mangler. Kontroller nøglen: `gpg --show-keys --fingerprint /etc/apt/keyrings/baptgosse.gpg`.

Fjern: `sudo apt purge openstentor baptgosse-release`. Hvis `baptgosse-release` aldrig blev installeret, så også
`sudo rm /etc/apt/sources.list.d/baptgosse.sources /etc/apt/keyrings/baptgosse.gpg`.

### Arch, Manjaro, EndeavourOS (x86-64, ARM64)

```
curl -fsSL https://packages.baptgosse.eu/arch/baptgosse.asc | sudo pacman-key --add - && sudo pacman-key --lsign-key 81F9713FF802032E525D7450016A27829811841F && sudo pacman -U https://packages.baptgosse.eu/arch/baptgosse-release.pkg.tar.zst
printf '\n[baptgosse]\nInclude = /etc/pacman.d/baptgosse-mirrorlist\n' | sudo tee -a /etc/pacman.conf >/dev/null && sudo pacman -Syu openstentor
```

Den første kommando stoler kun på den nøgle, hvis fingeraftryk du angiver: den fejler, hvis den hentede nøgle er en anden.
En pakke kan ikke ændre `pacman.conf`, så filen peger kun på `/etc/pacman.d/baptgosse-mirrorlist`, en fil,
som `baptgosse-release` ejer og opdaterer.

Fjern: `sudo pacman -Rns openstentor baptgosse-release`, slet de to `[baptgosse]`-linjer i
`/etc/pacman.conf`, og kør derefter `sudo pacman-key --delete 81F9713FF802032E525D7450016A27829811841F`.

### openSUSE Leap 16.0, Tumbleweed (x86-64, ARM64)

```
sudo zypper addrepo https://packages.baptgosse.eu/rpm-suse/baptgosse.repo
sudo zypper install baptgosse-release openstentor
```

Første gang viser `zypper` nøglen med dens fingeraftryk og spørger, om du stoler på den: sammenlign det med det ovenfor.
Tjek nøglen uden at installere noget: `curl -fsSL https://packages.baptgosse.eu/rpm-suse/baptgosse.asc | gpg --show-keys --fingerprint`.

Fjern: `sudo zypper remove openstentor baptgosse-release`.

### AlmaLinux, Rocky Linux, CentOS Stream, RHEL 10 (x86-64, ARM64)

```
sudo dnf config-manager --add-repo https://packages.baptgosse.eu/rpm-el10/baptgosse.repo
sudo dnf install baptgosse-release openstentor
```

Kender `dnf` ikke `config-manager`, så kør først `sudo dnf install dnf-plugins-core`. Derefter spørger `dnf`, om nøglen skal importeres:
sammenlign dens fingeraftryk med det ovenfor. ffmpeg, som konverterer lydene, kommer fra EPEL: `sudo dnf install epel-release`
før den anden kommando. Tjek nøglen uden at installere noget: `curl -fsSL https://packages.baptgosse.eu/rpm-el10/baptgosse.asc | gpg --show-keys --fingerprint`.

Fjern: `sudo dnf remove openstentor baptgosse-release`.

### Andre distributioner

AppImage, arkiver, Nix og Flatpak: se de næste afsnit.

## Din distribution

Én pakke dækker en hel familie: Ubuntu, Zorin OS og Pop!_OS bruger den samme deb, AlmaLinux og Rocky Linux den samme rpm. [Download-siden](https://openstentor.baptgosse.eu/downloads/) finder din distribution ud fra navnet og giver filen og kommandoen for dens familie; denne tabel er den samme liste. »Baseret på« er den ældste base, filen kan installeres på: deb kræver glibc 2.35 (Debian 12, Ubuntu 22.04), Fedora-rpm'en er bygget på Fedora 44, den til RHEL på RHEL 10, den til openSUSE på Leap 16.0. En ældre base kan ikke installere filen, og AppImage kræver den samme glibc: brug Flatpak, med dens begrænsninger, eller byg fra kildekoden.

<!-- distributions -->
| Distribution | Pakke | Installér filen | Baseret på |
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

På Bazzite, Silverblue, Kinoite, Bluefin og Aurora lægger kommandoen pakken oven på med `rpm-ostree`: genstart for at bruge den. På openSUSE MicroOS, Aeon og Kalpa kommer filen med i det næste snapshot, og systemet skal genstartes. På SteamOS er systemmapperne skrivebeskyttede, og en opdatering af SteamOS sletter det, der blev lagt dér: brug AppImage fra din hjemmemappe. Udev-reglen og beskyttelsen mod fastfrysning kræver systemet og er ikke prøvet dér.

Prøvet i en container, uden mixer: openSUSE Leap og Tumbleweed (zypper), AlmaLinux, Rocky Linux og CentOS Stream (dnf), Alpine (apk), NixOS (en virtuel maskine) og Flatpak (dens egen sandkasse). Hver prøve installerer filen, kører `openstentor --version`, åbner hver side med den simulerede mixer uden grafikkort, opdaterer fra den forrige version, når den har samme slags fil, og fjerner den igen. Ikke prøvet: RHEL selv, postmarketOS, openSUSE MicroOS, SteamOS og de systemer, der bruger en andens pakke.

### openSUSE (Tumbleweed, Leap, MicroOS)

Rpm'en `openstentor-<version>-1.suse.<processor>.rpm` er bygget på Leap 16.0 og kan også installeres på Tumbleweed. `sudo zypper install --allow-unsigned-rpm ./<file>` installerer den sammen med det, den har brug for: `pipewire-tools`, `udisks2`, `xdg-utils`, en fildialog (`zenity` eller `kdialog`) og en `ffmpeg` (`ffmpeg-7` fra systemets kilder eller den fra Packman). Valgmuligheden er nødvendig, fordi pakken endnu ikke er signeret. Opdater ved at installere den næste fil på samme måde: vagten genstartes ikke. Fjern: `sudo zypper remove openstentor`. På MicroOS: `sudo transactional-update pkg install --allow-unsigned-rpm ./<file>`, og genstart derefter (ikke prøvet).

### RHEL 10, AlmaLinux, Rocky Linux, CentOS Stream

Rpm'en `openstentor-<version>-1.el10.<processor>.rpm` er bygget på AlmaLinux 10 med bibliotekerne fra RHEL 10. RHEL leveres uden ffmpeg, som konverterer lydene: den kommer fra EPEL (`sudo dnf install epel-release`, derefter `sudo dnf install ffmpeg-free`) eller fra RPM Fusion, så pakken anbefaler den kun, og alt virker uden den undtagen konvertering af lyde og optagelser. Installér: `sudo dnf install ./<file>`; fjern: `sudo dnf remove openstentor`. RHEL 9 og ældre (glibc 2.34) kan ikke køre filen: brug Flatpak eller byg fra kildekoden. RHEL selv er ikke prøvet: det kræver et abonnement, og filen er bygget med de samme kilder og biblioteker som den til AlmaLinux.

### Alpine og postmarketOS

To apk-pakker pr. processor, lavet af musl-arkivet uden at kompilere igen: `openstentor` og `openstentor-openrc`, tjenesten til beskyttelsen mod fastfrysning, som installeres med OpenRC. Indtil det signerede arkiv findes: `sudo apk add --allow-untrusted ./openstentor-<version>-r0.x86_64.apk ./openstentor-openrc-<version>-r0.x86_64.apk`. De medbringer `ffmpeg`, `pipewire-tools`, `udisks2`, `xdg-utils` og `zenity`. Start vagten med `sudo rc-update add openstentor-guard default && sudo rc-service openstentor-guard start`: der kører en vagt for hver tilsluttet mixer, og hvis du stopper tjenesten, bliver de ved med at køre, til mixeren frakobles. Udev-reglen giver brugeren ved skærmen adgang til mixeren med udev (eudev) og elogind; med mdev alene kan kun root åbne den. Fjern: `sudo apk del openstentor-openrc openstentor`. postmarketOS bruger de samme pakker; ikke prøvet, prøven kører i Alpine.

### Void, Gentoo, Slackware, Snap

**Void Linux.** `openstentor-<version>_1.<processor>.xbps` (`x86_64` eller `aarch64`, og `-musl` til musl-varianten), lavet af arkivet med den samme libc: `xbps-rindex -a ./openstentor-<version>_1.x86_64.xbps && sudo xbps-install --repository=. openstentor`. Den medbringer `ffmpeg`, `pipewire`, `udisks2`, `xdg-utils` og `zenity` samt en runit-tjeneste til vagten: `sudo ln -s /etc/sv/openstentor-guard /var/service/`. `packaging/linux/void/srcpkgs/openstentor/template` er skabelonen til void-packages, endnu ikke bygget. Xbps-pakkerne er prøvet i en container, uden mixer.

**Gentoo.** Overlayet er mappen `packaging/gentoo`: `media-sound/openstentor` bygges fra kildekoden med de medfølgende crates (Rust 1.92), `media-sound/openstentor-bin` tager versionens arkiv. Læg mappen, hvor Portage læser et overlay, lav `Manifest` med `pkgdev manifest`, når versionen er udgivet, og kør derefter `sudo emerge media-sound/openstentor-bin`. Med OpenRC starter du vagten med `rc-update add openstentor-guard default`. Ikke prøvet: det kræver Portage-træet.

**Slackware.** `openstentor-<version>-x86_64-1_bg.txz`, lavet af `packaging/slackware/openstentor.SlackBuild` ud fra glibc-arkivet. Den er til Slackware -current: programmet kræver glibc 2.35, og Slackware 15.0 har 2.33. `sudo upgradepkg --install-new ./<file>`, og start derefter `/etc/rc.d/rc.openstentor-guard` fra `rc.local`. Kun installation, opgradering og fjernelse er prøvet, i et basisbillede uden skrivebord, og programmet blev ikke kørt dér.

**Snap.** `snap/snapcraft.yaml` bygger `openstentor_<version>_<arch>.snap`: `sudo snap install --dangerous ./<file>`, og forbind derefter i hånden `sudo snap connect openstentor:raw-usb`, ellers er mixeren uden for rækkevidde. Vagten og mixerens lager virker ikke i en snap. Udgivelse i Snap Store kræver en konto og overlades til vedligeholderen.

**GNU Guix og Solus** har ingen pakke: begge bygger fra kildekoden i deres eget arkiv med deres egen Rust, og AppImage, Flatpak og arkivet kører allerede dér.

## Den korte vej for hver distribution

Tabellen installerer én fil, du har hentet; den opdaterer sig ikke selv. Brug hellere arkiverne ovenfor, når dit system har et.

| Distribution | Kommando |
|--------------|----------|
| Fedora, Nobara, Bazzite (RPM) | `sudo dnf install ./openstentor-<version>-1.fc44.x86_64.rpm` |
| Fedora Silverblue, Kinoite, Bazzite | `rpm-ostree install ./openstentor-<version>-1.fc44.x86_64.rpm`, og genstart derefter |
| openSUSE Tumbleweed, Leap | `sudo zypper install --allow-unsigned-rpm ./openstentor-<version>-1.suse.x86_64.rpm` |
| AlmaLinux, Rocky Linux, RHEL, CentOS Stream 10 | `sudo dnf install ./openstentor-<version>-1.el10.x86_64.rpm` |
| Debian, Ubuntu, Mint, Pop!_OS | `sudo apt install ./openstentor_<version>_amd64.deb` (`arm64` på ARM) |
| Arch, Manjaro, EndeavourOS | `sudo pacman -U ./openstentor-<version>-1-x86_64.pkg.tar.zst` (`aarch64` på ARM) |
| NixOS | se [Nix](#nix) |
| Enhver anden distribution | AppImage: `chmod +x OpenStentor-<version>-x86_64.AppImage && ./OpenStentor-<version>-x86_64.AppImage` |
| Alpine, postmarketOS | `sudo apk add --allow-untrusted ./openstentor-<version>-r0.x86_64.apk ./openstentor-openrc-<version>-r0.x86_64.apk` |
| Uforanderlige systemer eller kun sandkasse | Flatpak, med begrænsninger: se [Flatpak](#flatpak) |

RPM- og deb-pakkerne henter selv de programmer, de skal bruge. AppImage, Flatpak og Nix
(uden for NixOS) kræver de programmer, der er nævnt nedenfor, på værten.

Programmet taler ni sprog. Kinesisk kræver en skrifttype med han-tegnene på systemet: de fleste skriveborde har allerede en, og pakkerne foreslår den kun. Uden en sådan skrifttype kan de kinesiske tegn vises som tomme firkanter: installér en, for eksempel Noto Sans CJK.

## Fra en version med det tidligere navn

Programmet hed OpenCaster, før den første offentlige version udkom. <!-- FORMER name -->

1. Installer OpenStentor. Dets rpm-, deb- og Arch-pakker fjerner selv en pakke med det tidligere navn; på
   Windows erstatter den nye `.msi` den gamle. På macOS lægger du det gamle program i papirkurven.
2. Hvis den gamle version blev installeret i hånden, så kør `packaging/linux/remove-former.sh` fra kildetræet, én gang
   med `sudo` for hele systemets filer og én gang uden for filerne i din hjemmemappe. Scriptet viser
   listen og spørger. Begge kan være installeret imens: to vagter, der læser den samme konsol, gør ingen skade.
3. Tag konsollen ud, og sæt den i igen, når du ikke har brug for den: så stopper den gamle vagt. Stop den ikke,
   mens konsollen er tilsluttet.

Ved første start kopierer OpenStentor den gamle versions shows, indstillinger og tilstand og lader originalerne
ligge. Det åbner shows, boards og stemmeprofiler, som den gamle version har gemt. En kerneparameter, som det gamle hjælpeprogram har sat,
virker stadig: `openstentor-protect` genkender den. To ting bliver ikke taget med: »Start ved login«, som du
skal slå til igen i Indstillinger, og de mikrofonkilder, der blev lavet på siden Computer, og som bliver ved med at virke, men ikke
længere står på listen (filerne `60-*.conf` i `~/.config/pipewire/pipewire.conf.d`, som skal slettes i hånden).

## Programmer, der skal bruges

OpenStentor kalder disse programmer; de pakker, der hører til systemet, afhænger af dem.

| Program | Pakke (Fedora / Debian / Arch) | Bruges til |
|---------|--------------------------------|------------|
| `ffmpeg` | ffmpeg-free eller ffmpeg / ffmpeg / ffmpeg | at konvertere optagelser og lyde til pads |
| `pw-dump`, `pw-record`, `pw-play` | pipewire-utils / pipewire-bin / pipewire | konsollens lydenheder og niveaumålere |
| `udisksctl` | udisks2 / udisks2 / udisks2 | at montere konsollens lager |
| `zenity` eller `kdialog` | zenity eller kdialog | filvinduer |
| `xdg-open` | xdg-utils | at åbne links og mapper |

## Adgang til konsollen (udev)

Pakkerne installerer `70-openstentor.rules`, som mærker konsollens `hidraw`-knude med `uaccess`, så
den bruger, der er logget ind, kan åbne den uden at være root. Pakken tager reglen i brug med det samme, også for en konsol,
der allerede er tilsluttet. Til AppImage og Flatpak installerer du den én gang i hånden:

```
sudo install -Dm644 70-openstentor.rules /etc/udev/rules.d/70-openstentor.rules
sudo udevadm control --reload-rules
```

(filen ligger i `packaging/linux/` i kildekoden og under `share/openstentor/udev/` i Flatpak).

## Beskyttelse mod, at konsollen fryser

Når et program først har talt med konsollen, melder konsollen hver ændring til computeren og venter,
til meldingen er læst. Hvis intet længere læser dens kontrolgrænseflade, venter den i det uendelige: fadere og
knapper svarer ikke, før den genstartes. Noget skal blive ved med at læse.

### Vagten

Pakkerne installerer den, og der er intet at sætte op: ingen kommando, ingen genstart, ingen opstartsparameter.

1. `openstentor-guard` er et lille program, der gør én ting: det læser kontrolgrænsefladen på én
   konsol og kasserer alt. Det skriver aldrig til den.
2. En udev-regel starter det som en tjeneste, så snart en RØDE-konsol bliver sat i, uanset model og USB-
   tilstand: `openstentor-guard@hidraw12.service`, én for hver konsol.
3. Linux giver hvert program sin egen kopi af det, konsollen sender, så vagten tager intet fra
   OpenStentor. Den sover mellem to meldinger, uden en timer.
4. Den kører uden nogen af rootbrugerens rettigheder: intet netværk, én enhed, kun læsning.
5. Før OpenStentor åbner en konsol, kontrollerer det, at en vagt lytter til netop den konsol, eller at
   kernen gør det (se nedenfor). Ellers åbner det den ikke og siger, hvad du skal gøre.
6. Vagten stopper, når konsollen tages ud, og aldrig før: en opdatering genstarter den ikke, og
   hvis pakken fjernes, stopper den ikke.

Hvad den hviler på, trin for trin: [docs/architecture/freeze-guard.md](architecture/freeze-guard.md).

Sådan kontrollerer du den:

```
openstentor info                                  # Protection:  active (the guard is listening to the console)
systemctl list-units 'openstentor-guard@*'        # én linje pr. konsol, active (running)
```

For at fjerne den skal du fjerne pakken og så tage konsollen ud én gang. For at beholde pakken uden vagten:
`sudo systemctl mask openstentor-guard@.service`, og tag så konsollen ud og sæt den i igen. Stop ikke
tjenesten, mens konsollen er tilsluttet: hvis et program har talt med konsollen, fryser den ved
næste ændring.

| Installeret fra | Vagt |
|-----------------|------|
| rpm, deb, Arch | ja, også for en konsol, der allerede er tilsluttet |
| NixOS-modul | ja (`freezeProtection`) |
| arkivet `openstentor-<version>-linux-<arch>.tar.gz` | `sudo tar -xzf openstentor-*-linux-*.tar.gz -C /`, og kør derefter `sudo /usr/libexec/openstentor/openstentor-guard-reload` |
| kildekode | `just install`, og `just uninstall` for at fjerne den |
| apk (Alpine, postmarketOS) | med OpenRC: `rc-update add openstentor-guard default` (se ovenfor) |
| AppImage, Flatpak | nej: de kan ikke installere en tjeneste. Installer arkivet ovenfor ved siden af, eller sæt kerneparameteren |

### Uden systemd

udev kan ikke starte et program, der skal køre længe, så din tjenestestyring må starte vagten. Det enkleste er
kerneparameteren nedenfor. Du kan også tage vagten fra arkivet og køre dette script som en tjeneste, der
startes igen, når den stopper, for eksempel som `/etc/sv/openstentor-guard/run` med runit eller med
`supervisor=supervise-daemon` og `respawn_delay=2` med OpenRC:

```sh
#!/bin/sh
# Vogter den første RØDE-konsol, der findes.
for uevent in /sys/class/hidraw/hidraw*/device/uevent; do
    grep -qs '^HID_ID=0003:000019F7:' "$uevent" || continue
    node=${uevent#/sys/class/hidraw/}
    exec /usr/libexec/openstentor/openstentor-guard "/dev/${node%%/*}"
done
sleep 2
```

OpenStentor genkender den vagt på samme måde som den anden. Ingen har endnu prøvet den på disse systemer.

### Kerneparameter

Kernen kan selv læse konsollen. Det kræver en opstartsparameter og en genstart. Til en Pro II:

```
usbhid.quirks=0x19f7:0x0094:0x00000400,0x19f7:0x0037:0x00000400,0x19f7:0x0092:0x00000400,0x19f7:0x0078:0x00000400
```

til en Duo:

```
usbhid.quirks=0x19f7:0x0095:0x00000400,0x19f7:0x0050:0x00000400,0x19f7:0x0093:0x00000400,0x19f7:0x0079:0x00000400
```

og til begge på samme computer, som deler pladserne, to USB-tilstande hver:

```
usbhid.quirks=0x19f7:0x0094:0x00000400,0x19f7:0x0095:0x00000400,0x19f7:0x0037:0x00000400,0x19f7:0x0050:0x00000400
```

Når du sætter parameteren, erstatter den alt det gamle: brug aldrig den ene models linje på en computer, der har begge. Vagten
dækker alle tilstande på alle konsoller.

Kernen tager **fire poster i alt**, for alle enheder tilsammen. Resten ignorerer den, og hvor `usbhid` er
et modul (Debian, Ubuntu), forhindrer en længere liste driveren i at starte: USB-tastaturer og -mus holder op med at
virke, med eller uden vagten. Tidligere versioner af denne side gav syv til fjorten poster: hvis du
har kopieret dem, så kør hjælpeprogrammet nedenfor, før du genstarter. OpenStentor advarer om en sådan liste. En anden `usbhid.quirks` skrives oven i den første: behold kun én.

De fire id'er er modellens normale USB-tilstande. Den anden USB-port, som ikke tager imod kommandoer, og
tilstanden til en firmwareopdatering er udeladt.

**Ingen pakke ændrer opstartsparametre.** Det gør du selv, med konsollen tilsluttet og et hjælpeprogram, der viser
sin plan først:

```
sudo /usr/libexec/openstentor/openstentor-protect            # vis planen, ændr intet
sudo /usr/libexec/openstentor/openstentor-protect apply      # vis planen, spørg, udfør
sudo /usr/libexec/openstentor/openstentor-protect undo       # fjern kun vores poster
```

Det beholder posterne for dine andre enheder og giver konsollen de pladser, der er tilbage, med dens aktuelle USB-id
først. En Pro II og en Duo deler dem, også når den ene af dem er taget ud. Med fire andre poster er der ikke plads til konsollen, og så siger hjælpeprogrammet det: brug vagten.

Det genkender rpm-ostree, grubby, GRUB (`/etc/default/grub`) og systemd-boot (`/etc/kernel/cmdline`),
gør intet, når det allerede er gjort, sletter aldrig en fil (ændrede filer får en kopi, `.openstentor.bak`),
og spørger, før det handler (`--yes` for at springe spørgsmålet over, `--method` for at gennemtvinge en metode, `--console
pro-ii` eller `--console duo`, når konsollen ikke er tilsluttet). Genstart bagefter: kernen læser
parameteren kun under opstart, og intet tager den i brug før. `openstentor info` fortæller, om
beskyttelsen er aktiv, og advarer, hvis næste genstart ville miste den. Scriptet ligger også i kildetræet
(`packaging/linux/openstentor-protect`), til AppImage, Flatpak og manuelle installationer.

Parameter og vagt kan bruges sammen. Hvis du har vagten, kan du fjerne parameteren med
`undo`.

## Nix

```
nix run github:BaptGosse/OpenStentor          # prøv det
nix develop github:BaptGosse/OpenStentor      # udviklingsmiljø
```

På NixOS tilføjer du flaket som input og slår modulet til. Det installerer pakken, udev-reglerne og
vagten mod frysning (slå den fra med `freezeProtection = false`). `kernelParameter = true` tilføjer kerneparameteren,
til en Pro II, til en Duo med `console = "duo"` eller til begge med `console = "both"`; poster for andre enheder skal så stå i
`otherQuirks`, ikke i en anden `usbhid.quirks`:

```nix
{
  imports = [ openstentor.nixosModules.default ];
  programs.openstentor.enable = true;
}
```

Flaken er låst: `flake.lock` fastlægger versionen af nixpkgs. Workflowet Builds bygger den på x86-64 og ARM64, kører den, åbner hver side, installerer og fjerner den fra en profil og starter en virtuel NixOS-maskine med modulet slået til, hvor programmet, udev-reglen og vagtens enhed eftersøges.

## Flatpak

Bundlen `OpenStentor-<version>-<processor>.flatpak` ligger i hver version: `flatpak install --user ./OpenStentor-<version>-x86_64.flatpak` (runtime hentes fra Flathub). Den bygges offline ud fra `Cargo.lock` med manifestet `packaging/linux/flatpak/io.github.baptgosse.OpenStentor.yml`. At indsende den til Flathub overlades til vedligeholderen: `packaging/linux/flatpak/flathub-manifest.sh` laver manifestet med versionens kildearkiv og listen over crates, som skal afleveres.

Det får sandkassen, og intet andet: `--device=all` (den eneste vej til `/dev/hidraw*`, og den blotlægger alle enheder), vinduet (Wayland eller X11 og grafikkortet), PipeWire-socketten, skrivebeskyttede visninger af `/run/openstentor-guard` og `/sys/module/usbhid` samt tjenesterne til meddelelser og statusfeltet. Den har ikke adgang til dine filer, til usb-diske eller til systembussen: `flatpak override --user --filesystem=<folder>` giver den en mappe.

Det virker ikke indeni: sandkassen kan hverken installere udev-reglen eller beskyttelsen mod fastfrysning (gør begge dele på værten, se ovenfor, og start derefter Flatpak igen), og runtime har hverken `pw-dump`, `pw-record`, `pw-play`, `udisksctl`, `ffmpeg`, `zenity` eller `kdialog`. Mixerens lydenheder, optagelse og afspilning, overførsler fra SD-kortet og padlageret, konvertering af lyde og fildialogerne er ikke tilgængelige. Foretræk en native pakke eller AppImage, når du kan. Bundlen er prøvet i en Flatpak-sandkasse, uden mixer.

## Bygning fra kildekoden

Rust 1.92 eller nyere, plus udviklingsfilerne til fontconfig og xkbcommon:

```
cargo build --release --locked -p openstentor -p openstentor-device
packaging/linux/stage.sh target/release/openstentor "$PWD/stage" /usr   # valgfrit, lægger filerne ud
```

Udgivelsesprofilen bruger fuld LTO, én codegen-enhed og fjernede symboler: sammenkædningen
tager fra nogle få minutter til en halv time og kræver omkring 7 GB ledig hukommelse. Til hurtige lokale builds bruger du
`cargo build -p openstentor`.

## Opdatering

En pakke fra et af vores arkiver opdateres sammen med systemet. Med Nix opdaterer du flaken (`nix flake update`) og bygger igen. En fil, du har installeret i hånden (rpm, deb, Flatpak, AppImage, arkiv, installationsprogram til Windows eller macOS), gør det ikke: installer den næste version oven på. Dine shows og indstillinger bliver liggende.

OpenStentor kan fortælle dig, at der er en ny version. Under Indstillinger, Om spørger **Søg efter en ny version** én gang og giver resultatet i én sætning: du har den nyeste version, der er en ny version, eller hvorfor den ikke kunne søge. **Søg én gang om dagen** er slået fra, til du slår det til. En søgning er én almindelig forespørgsel til `openstentor.baptgosse.eu` efter en fil på nogle få bytes, som nævner den seneste udgivelse (`https://openstentor.baptgosse.eu/version.json`). Den bærer navnet `OpenStentor` og intet andet: ingen version, intet system, intet id. Der hentes og installeres ingenting.

Når kontakten er slået til, søger programmet højst én gang om dagen, et minut eller mere efter start, aldrig mens en optagelse kører, og siger kun noget, når der er en ny version: én rolig linje, én gang for hver version, som „Ikke nu“ skjuler. Hvis OpenStentor kommer fra et af vores arkiver (dnf, zypper, apt eller pacman), siger linjen, at pakkehåndteringen bringer den nye version; ellers, også med Nix, åbner den downloadsiden. Uden vindue udskriver `openstentor check-update` (eller `openstentor --check-update`) resultatet og slutter med 0, uanset om der er noget nyt, og kun med en fejl, hvis den ikke kunne søge. Flatpak har ikke adgang til netværket og kan derfor ikke søge: den nyeste version står på downloadsiden.

## Afinstallation

Brug din pakkehåndtering (`dnf remove openstentor`, `apt remove openstentor`, `pacman -R openstentor`, `zypper remove openstentor`, `apk del openstentor-openrc openstentor`, `pkg delete openstentor` på FreeBSD). Arkiverne til de andre BSD’er har intet afinstallationsprogram: slet de filer, som `tar -tzf` viser.
Vagten for en konsol, der er tilsluttet, bliver ved, til du tager konsollen ud, så konsollen ikke
fryser. Hvis du har sat kerneparameteren, så kør `openstentor-protect undo`, før du fjerner pakken, eller
fra kildetræet bagefter. Indstillinger og shows bliver liggende i `~/.config/openstentor` og
`~/.local/share/openstentor`; fjern dem i hånden, hvis du vil.
