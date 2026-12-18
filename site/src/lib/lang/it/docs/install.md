# Installare OpenStentor

**Questa è una versione beta (0.4.1).** I pacchetti sono usciti, ma poco è stato confermato su una console vera, e i file per Windows, macOS e BSD sono stati aperti solo su macchine di prova, senza console. Non usarla per la prima volta durante una diretta, e salva prima le tue impostazioni. La via più breve è il repository rpm, deb o Arch descritto più sotto: OpenStentor si aggiorna così insieme al sistema. Tutti i file sono anche nella [pagina delle versioni](https://github.com/BaptGosse/OpenStentor/releases).

[Windows](#windows), [macOS](#macos), [FreeBSD](#freebsd), [OpenBSD, NetBSD e DragonFly](#openbsd-netbsd-and-dragonfly) o Linux qui sotto. Cosa funziona su ogni sistema è scritto in
[platforms.md](platforms.md).

## Nomi dei file

Ogni versione ha un file per ogni sistema e processore. I nomi non cambiano mai forma, così il pulsante di download
può essere calcolato a partire dal sistema e dal processore:

| Sistema | Processore | File consigliato | Altri file |
|--------|-----------|----------------|-------------|
| Windows 10, 11 | x86-64 | `openstentor-<version>-windows-x86_64.msi` | `openstentor-<version>-windows-setup.exe`, qualsiasi processore; `openstentor-<version>-windows-x86_64-portable.exe` e `openstentor-<version>-windows-x86_64.zip`, senza installazione |
| Windows 11 | ARM64 | `openstentor-<version>-windows-aarch64.msi` | lo stesso `-windows-setup.exe`; `-windows-aarch64-portable.exe` e `-windows-aarch64.zip` |
| Windows 10 | x86 a 32 bit | `openstentor-<version>-windows-i686.msi` | lo stesso `-windows-setup.exe`; `-windows-i686-portable.exe` e `-windows-i686.zip` |
| Windows 10, 11 | tutti e tre | `openstentor-<version>-windows.msixbundle`, solo quando sarà firmato | `openstentor-<version>-windows.appinstaller` accanto |
| macOS 12 e successivi | Apple silicon e Intel | `openstentor-<version>-macos-universal.dmg` | |
| Linux, glibc 2.35 e successive | x86-64 | `OpenStentor-<version>-x86_64.AppImage` | `openstentor_<version>_amd64.deb`, `openstentor-<version>-1.fc44.x86_64.rpm`, `openstentor-<version>-1.el10.x86_64.rpm`, `openstentor-<version>-1.suse.x86_64.rpm`, `openstentor-<version>-linux-x86_64.tar.gz`, `openstentor-<version>-1-x86_64.pkg.tar.zst`, `OpenStentor-<version>-x86_64.flatpak`, `openstentor_<version>_amd64.snap`, `openstentor-<version>_1.x86_64.xbps`, `openstentor-<version>_1.x86_64-musl.xbps`, `openstentor-<version>-x86_64-1_bg.txz` |
| Linux, glibc 2.35 e successive | ARM64 | `OpenStentor-<version>-aarch64.AppImage` | `openstentor_<version>_arm64.deb`, `openstentor-<version>-1.fc44.aarch64.rpm`, `openstentor-<version>-1.el10.aarch64.rpm`, `openstentor-<version>-1.suse.aarch64.rpm`, `openstentor-<version>-linux-aarch64.tar.gz`, `openstentor-<version>-1-aarch64.pkg.tar.zst`, `OpenStentor-<version>-aarch64.flatpak`, `openstentor_<version>_arm64.snap`, `openstentor-<version>_1.aarch64.xbps`, `openstentor-<version>_1.aarch64-musl.xbps` |
| Linux, glibc 2.35 e successive | ARMv7 con virgola mobile hardware | `openstentor_<version>_armhf.deb` | `openstentor-<version>-linux-armv7.tar.gz` |
| Linux, glibc 2.35 e successive | RISC-V 64 | `openstentor_<version>_riscv64.deb` | `openstentor-<version>-linux-riscv64.tar.gz` |
| Linux, glibc 2.35 e successive | x86 a 32 bit | `openstentor_<version>_i386.deb` | `openstentor-<version>-linux-i686.tar.gz` |
| Linux, musl (Alpine 3.24 e successive) | x86-64 | `openstentor-<version>-linux-musl-x86_64.tar.gz` | `openstentor-<version>-r0.x86_64.apk`, `openstentor-openrc-<version>-r0.x86_64.apk` |
| Linux, musl (Alpine 3.24 e successive) | ARM64 | `openstentor-<version>-linux-musl-aarch64.tar.gz` | `openstentor-<version>-r0.aarch64.apk`, `openstentor-openrc-<version>-r0.aarch64.apk` |
| FreeBSD 14 | x86-64 | `openstentor-<version>-freebsd14-amd64.pkg` | |
| FreeBSD 14 | ARM64 | `openstentor-<version>-freebsd14-aarch64.pkg` | |
| FreeBSD 15 | x86-64 | `openstentor-<version>-freebsd15-amd64.pkg` | |
| OpenBSD, NetBSD, DragonFly | x86-64 | `openstentor-<version>-openbsd-x86_64.tar.gz` | `-netbsd-` e `-dragonfly-` al posto di `-openbsd-` |

`<version>` non ha una `v` davanti. Gli archivi per Linux contengono una cartella `usr` da estrarre nella radice del sistema:
`sudo tar -xzf openstentor-<version>-linux-<processor>.tar.gz -C /`.

## Windows

Windows 10 e 11 sono le uniche versioni di Windows per cui OpenStentor viene compilato: Rust richiede Windows 10 dalla 1.78, e il
programma non è mai stato provato su nulla di più vecchio.

Ci sono tre modi per installarlo, con lo stesso aspetto e lo stesso risultato:

- **Il file `.msi`** (consigliato): aprilo e segui la procedura guidata. Chiede la cartella e se aggiungere un collegamento nel
  menu Start e sul desktop e il comando `openstentor` ai nuovi terminali, e alla fine propone di aprire OpenStentor.
  Parla la lingua di Windows: inglese, francese, tedesco, spagnolo, italiano, olandese, russo, cinese (semplificato) e
  danese. Una versione più vecchia, compresa la 0.1.0, viene sostituita e App installate mantiene una sola voce.
- **Il file `-windows-setup.exe`**: un solo file per i tre processori. Sceglie l’MSI giusto, mostra le stesse pagine nelle stesse
  lingue e lo installa. Si rimuove da App installate, come l’MSI, che resta l’unica voce.
  Pesa circa tre volte di più, perché li contiene tutti e tre.

Altri due non richiedono installazione, per una chiavetta USB o un computer su cui non si può installare:

- **Il programma portatile**, `openstentor-<version>-windows-<processor>-portable.exe`: un solo file, da prendere quando non vuoi altro. Aprilo dove si trova. Tiene impostazioni, show, registrazioni e cache in una cartella `OpenStentor-data` accanto a sé, e non scrive nulla in `%APPDATA%`, `%LOCALAPPDATA%` né nel registro. Quello che elimini va nella cartella `Trash` al suo interno, che svuoti tu. Se non può scrivere lì (unità in sola lettura, Program Files) lo dice e usa le cartelle abituali. Se un’altra copia di OpenStentor è già in esecuzione, risponde quella e il programma portatile lo dice: chiudi prima l’altra del tutto. Non può avviarsi con Windows, le sue notifiche compaiono con il nome di Windows PowerShell, e Windows lo blocca come gli altri file, perché non è firmato (vedi sotto).
- **Il file `.zip`**: estrai l’archivio dove vuoi e apri `OpenStentor.exe`; contiene anche il programma da riga di comando, `bin\openstentor.exe`. Usa `%APPDATA%\openstentor` come l’MSI, a meno che accanto a `OpenStentor.exe` ci sia una cartella chiamata `OpenStentor-data`: creane una per renderlo portatile anch’esso, e il programma da riga di comando la segue.

Installazioni silenziose, per gli script e per un parco di computer:

```
msiexec /i openstentor-<version>-windows-x86_64.msi /qn
msiexec /i openstentor-<version>-windows-x86_64.msi /qn DESKTOPSHORTCUT=1 STARTMENUSHORTCUT=0 ADDTOPATH=0 INSTALLFOLDER="D:\OpenStentor"
openstentor-<version>-windows-setup.exe /VERYSILENT /SUPPRESSMSGBOXES /TASKS="desktop,startmenu,path" /DIR="D:\OpenStentor"
msiexec /x openstentor-<version>-windows-x86_64.msi /qn
```

Rimuovere OpenStentor non cancella mai i tuoi show, i tuoi suoni e le tue impostazioni: restano in `%APPDATA%\openstentor`,
e la procedura guidata lo dice prima di rimuovere qualsiasi cosa.

I file non sono ancora firmati: Windows mostra «Windows ha protetto il PC»; scegli «Ulteriori
informazioni», poi «Esegui comunque».

**MSIX.** Il file `.msixbundle` è il formato del Microsoft Store e del pulsante «Installa» di Windows 11. Non viene
offerto a nessuno finché non è firmato, perché Windows rifiuta un pacchetto non firmato o firmato da uno sconosciuto.
Quando ci sarà un certificato (secret `MSIX_CERTIFICATE` e `MSIX_CERTIFICATE_PASSWORD`, variabili `MSIX_IDENTITY_NAME`
e `MSIX_PUBLISHER`), il bundle sarà firmato e arriverà con un `.appinstaller` che il sito serve; un doppio clic su di esso
installa il bundle e lo tiene aggiornato. Nello Store lo firma Microsoft. Che cosa cambia rispetto all’MSI:

| | MSI, setup, zip | MSIX |
|-|-----------------|------|
| Dove sta il programma | `C:\Program Files\OpenStentor` | `C:\Program Files\WindowsApps`, in sola lettura |
| Show, suoni, libreria | `%APPDATA%\openstentor` | `Documents\openstentor`, così rimuovere il pacchetto li conserva |
| Impostazioni e cache | `%APPDATA%`, `%LOCALAPPDATA%` | le stesse cartelle, ma private del pacchetto e rimosse con lui |
| Avvio all’accesso | chiave `Run` del registro | l’attività di avvio del pacchetto (Impostazioni, App, Avvio) |
| Comando `openstentor` | `PATH` | un alias di esecuzione, senza modificare `PATH` |

La prima volta che l’MSIX parte, copia gli show e la libreria da `%APPDATA%\openstentor` in `Documents\openstentor`,
e lascia gli originali dove erano. I due formati si possono installare affiancati; tienine uno solo.

Per convertire i suoni serve ffmpeg: `winget install Gyan.FFmpeg`.

## macOS

Apri il file `.dmg` e trascina OpenStentor in Applicazioni. L’applicazione non è ancora autenticata (notarizzata) da Apple: la prima
volta macOS rifiuta di aprirla; vai in Impostazioni di Sistema, Privacy e sicurezza, e scegli «Apri comunque».

Gli indicatori di livello ascoltano l’audio USB della console, quindi macOS chiede l’accesso al microfono.
Non viene registrato né inviato nulla; se rifiuti, tutto funziona tranne gli indicatori. Per convertire i suoni serve
ffmpeg: `brew install ffmpeg`.

## FreeBSD

Prendi il `.pkg` della tua versione, 14 o 15: un pacchetto si installa solo sulla versione per cui è stato fatto.

```
sudo pkg add ./openstentor-<version>-freebsd14-amd64.pkg
sudo pkg install libxkbcommon dejavu ffmpeg pipewire
```

Crea il gruppo `openstentor`. Per raggiungere una console, carica il driver, entra nel gruppo e lascia che la regola le dia la console. Una console collegata riceve il gruppo da sola; lo script serve per quelle che c’erano già all’avvio della macchina:

```
sudo kldload hidraw
sudo sysrc -f /boot/loader.conf hidraw_load=YES
sudo pw groupmod openstentor -m "$USER"
sudo sysrc openstentor_hidraw_enable=YES
sudo service devd restart
sudo service openstentor_hidraw start
```

Accedi di nuovo perché il gruppo conti. Se OpenStentor dice di non avere il permesso di aprire la console, gli stessi passaggi sono nella sua pagina. La finestra ha bisogno di un font, di una sessione X11 o Wayland e di `libxkbcommon`; per convertire i suoni serve ffmpeg e per l’anteprima `pw-play`. L’archiviazione dei pad si usa quando la monti, per esempio con `sudo mount -t msdosfs /dev/da0s1 /mnt`, o quando lo fa il tuo desktop; OpenStentor non monta né formatta mai un disco. Provato in una macchina virtuale, senza console: [platforms.md](platforms.md#freebsd).

## OpenBSD, NetBSD e DragonFly

Decomprimi l’archivio nella radice, così i file finiscono in `/usr/local`: `sudo tar -xzf openstentor-<version>-openbsd-x86_64.tar.gz -C /`. La finestra ha bisogno di un font, di libxkbcommon e di una sessione X11. Questi sistemi aprono l’interfaccia solo con la console simulata (`openstentor --demo`): non hanno accesso alla console, e [platforms.md](platforms.md#openbsd-netbsd-and-dragonfly) dice perché. Provato in una macchina virtuale, senza console.

## Linux

Obiettivo: dal download a una console collegata in due minuti. Due passi:

1. installa il pacchetto (percorso breve qui sotto);
2. collega la console e avvia OpenStentor.

L’AppImage e il Flatpak richiedono un terzo passo, vedi [Protezione dai blocchi](#freeze-protection).

I pacchetti sono nella [pagina delle versioni](https://github.com/BaptGosse/OpenStentor/releases). Fedora, Debian, Ubuntu e Arch
hanno anche un [repository](#repositories): lo aggiungi una volta, e poi il sistema aggiorna OpenStentor insieme al resto.
Ogni file è elencato in `SHA256SUMS` e ha un’attestazione di provenienza della compilazione:

```
sha256sum -c SHA256SUMS --ignore-missing
gh attestation verify <file> --repo BaptGosse/OpenStentor
```

## Repository

Due comandi per sistema, poi `dnf upgrade`, `apt upgrade` o `pacman -Syu` tengono OpenStentor aggiornato. I
repository sono firmati. La chiave del progetto ha questa impronta, da confrontare prima di fidarti:

```
81F9713FF802032E525D7450016A27829811841F
```

Il repository è condiviso dai programmi di BaptGosse: [BaptGosse/linux-packages](https://github.com/BaptGosse/linux-packages). Il pacchetto di questo
si chiama `openstentor`. I file dei repository sono piccoli: l’indirizzo e la chiave stanno in un pacchetto, `baptgosse-release`, che
i comandi qui sotto installano insieme all’applicazione, così un futuro cambio di indirizzo o di chiave ti raggiunge con
un normale aggiornamento. Per sapere come viene costruito e pubblicato, vedi [repositories.md](repositories.md).

**Se hai aggiunto il repository di OpenStentor per la 0.2.0**, non devi fare nulla: il prossimo aggiornamento normale porta il
computer su questo. `dnf` chiede ancora una volta di accettare la chiave, che è la stessa, perché ricorda una risposta per ogni indirizzo.
Su Debian e Arch il pacchetto con l’indirizzo mantiene il suo nome, `openstentor-release`, e così la sezione
`[openstentor]` di `pacman.conf`.

### Fedora, Nobara, Bazzite e altri sistemi rpm (x86-64, ARM64)

```
sudo dnf config-manager addrepo --from-repofile=https://packages.baptgosse.eu/rpm/baptgosse.repo
sudo dnf install baptgosse-release openstentor
```

La prima volta `dnf` mostra la chiave e la sua impronta e chiede di importarla: confrontala con quella qui sopra.
Con dnf 4 (Fedora 40 e precedenti) il primo comando è
`sudo dnf config-manager --add-repo https://packages.baptgosse.eu/rpm/baptgosse.repo`.
Su Silverblue, Kinoite e Bazzite:
`sudo curl -fsSLo /etc/yum.repos.d/baptgosse.repo https://packages.baptgosse.eu/rpm/baptgosse.repo && rpm-ostree install baptgosse-release openstentor`,
poi riavvia.

Per controllare la chiave senza installare nulla:
`curl -fsSL https://packages.baptgosse.eu/rpm/baptgosse.asc | gpg --show-keys --fingerprint`.

Per rimuovere: `sudo dnf remove openstentor baptgosse-release`. La chiave resta nel database di rpm; per toglierla, trovala
con `rpm -qa gpg-pubkey --qf '%{NAME}-%{VERSION}-%{RELEASE} %{SUMMARY}\n'` e dai il suo nome a `sudo rpm -e`.

### Debian, Ubuntu, Mint, Pop!_OS (amd64, arm64, armhf, riscv64, i386)

```
sudo curl -fsSL --create-dirs -o /etc/apt/keyrings/baptgosse.gpg https://packages.baptgosse.eu/deb/baptgosse.gpg -o /etc/apt/sources.list.d/baptgosse.sources https://packages.baptgosse.eu/deb/baptgosse.sources
sudo apt update && sudo apt install baptgosse-release openstentor
```

La chiave vale solo per questo repository (`Signed-By` nel file `.sources`), mai `apt-key`. Se manca `curl`, si installa con
`sudo apt install curl`. Per controllare la chiave: `gpg --show-keys --fingerprint /etc/apt/keyrings/baptgosse.gpg`.

Per rimuovere: `sudo apt purge openstentor baptgosse-release`. Se `baptgosse-release` non è mai stato installato, esegui anche
`sudo rm /etc/apt/sources.list.d/baptgosse.sources /etc/apt/keyrings/baptgosse.gpg`.

### Arch, Manjaro, EndeavourOS (x86-64, ARM64)

```
curl -fsSL https://packages.baptgosse.eu/arch/baptgosse.asc | sudo pacman-key --add - && sudo pacman-key --lsign-key 81F9713FF802032E525D7450016A27829811841F && sudo pacman -U https://packages.baptgosse.eu/arch/baptgosse-release.pkg.tar.zst
printf '\n[baptgosse]\nInclude = /etc/pacman.d/baptgosse-mirrorlist\n' | sudo tee -a /etc/pacman.conf >/dev/null && sudo pacman -Syu openstentor
```

Il primo comando si fida solo della chiave di cui indichi l’impronta: fallisce se la chiave scaricata è un’altra.
Un pacchetto non può modificare `pacman.conf`, quindi questo file rimanda soltanto a `/etc/pacman.d/baptgosse-mirrorlist`, un file
che appartiene a `baptgosse-release` e che questo pacchetto aggiorna.

Per rimuovere: `sudo pacman -Rns openstentor baptgosse-release`, cancella le due righe `[baptgosse]` di
`/etc/pacman.conf`, poi `sudo pacman-key --delete 81F9713FF802032E525D7450016A27829811841F`.

### openSUSE Leap 16.0, Tumbleweed (x86-64, ARM64)

```
sudo zypper addrepo https://packages.baptgosse.eu/rpm-suse/baptgosse.repo
sudo zypper install baptgosse-release openstentor
```

La prima volta `zypper` mostra la chiave con la sua impronta e chiede se fidarsi: confrontala con quella qui sopra.
Controllare la chiave senza installare nulla: `curl -fsSL https://packages.baptgosse.eu/rpm-suse/baptgosse.asc | gpg --show-keys --fingerprint`.

Rimuovere: `sudo zypper remove openstentor baptgosse-release`.

### AlmaLinux, Rocky Linux, CentOS Stream, RHEL 10 (x86-64, ARM64)

```
sudo dnf config-manager --add-repo https://packages.baptgosse.eu/rpm-el10/baptgosse.repo
sudo dnf install baptgosse-release openstentor
```

Se `dnf` non conosce `config-manager`, esegui prima `sudo dnf install dnf-plugins-core`. Poi `dnf` chiede di importare la chiave:
confronta la sua impronta con quella qui sopra. ffmpeg, che converte i suoni, viene da EPEL: `sudo dnf install epel-release`
prima del secondo comando. Controllare la chiave senza installare nulla: `curl -fsSL https://packages.baptgosse.eu/rpm-el10/baptgosse.asc | gpg --show-keys --fingerprint`.

Rimuovere: `sudo dnf remove openstentor baptgosse-release`.

### Altre distribuzioni

AppImage, archivi, Nix e Flatpak: vedi le sezioni successive.

## La tua distribuzione

Un solo pacchetto serve un’intera famiglia: Ubuntu, Zorin OS e Pop!_OS usano lo stesso deb, AlmaLinux e Rocky Linux lo stesso rpm. La [pagina dei download](https://openstentor.baptgosse.eu/downloads/) trova la tua distribuzione dal nome e dà il file e il comando della sua famiglia; questa tabella è la stessa lista. «Basata su» è la base più vecchia su cui il file si installa: il deb richiede glibc 2.35 (Debian 12, Ubuntu 22.04), l’rpm di Fedora è compilato su Fedora 44, quello di RHEL su RHEL 10, quello di openSUSE su Leap 16.0. Una base più vecchia non può installare il file, e l’AppImage richiede la stessa glibc: usa il Flatpak, con i suoi limiti, o compila dai sorgenti.

<!-- distributions -->
| Distribuzione | Pacchetto | Installare il file | Basata su |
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

Su Bazzite, Silverblue, Kinoite, Bluefin e Aurora il comando sovrappone il pacchetto con `rpm-ostree`: riavvia per usarlo. Su openSUSE MicroOS, Aeon e Kalpa il file entra nella prossima istantanea e il sistema deve riavviarsi. Su SteamOS le cartelle di sistema sono in sola lettura e un aggiornamento di SteamOS cancella ciò che vi è stato messo: usa l’AppImage dalla tua cartella personale. La regola udev e la protezione dal blocco richiedono il sistema e non sono state provate lì.

Provato in un container, senza console: openSUSE Leap e Tumbleweed (zypper), AlmaLinux, Rocky Linux e CentOS Stream (dnf), Alpine (apk), NixOS (una macchina virtuale) e il Flatpak (la sua sandbox). Ogni prova installa il file, esegue `openstentor --version`, apre ogni pagina con la console simulata senza scheda grafica, aggiorna dalla versione precedente quando ha lo stesso tipo di file, e lo rimuove. Non provati: RHEL stessa, postmarketOS, openSUSE MicroOS, SteamOS e i sistemi che usano il pacchetto di un altro.

### openSUSE (Tumbleweed, Leap, MicroOS)

L’rpm `openstentor-<version>-1.suse.<processor>.rpm` è compilato su Leap 16.0 e si installa anche su Tumbleweed. `sudo zypper install --allow-unsigned-rpm ./<file>` lo installa con ciò che serve: `pipewire-tools`, `udisks2`, `xdg-utils`, una finestra di dialogo per i file (`zenity` o `kdialog`) e un `ffmpeg` (il `ffmpeg-7` dei repository del sistema, o quello di Packman). L’opzione serve perché il pacchetto non è ancora firmato. Per aggiornare installa il file successivo allo stesso modo: il guardiano non viene riavviato. Rimuovere: `sudo zypper remove openstentor`. Su MicroOS: `sudo transactional-update pkg install --allow-unsigned-rpm ./<file>`, poi riavvia (non provato).

### RHEL 10, AlmaLinux, Rocky Linux, CentOS Stream

L’rpm `openstentor-<version>-1.el10.<processor>.rpm` è compilato su AlmaLinux 10, con le librerie di RHEL 10. RHEL non include ffmpeg, che converte i suoni: arriva da EPEL (`sudo dnf install epel-release`, poi `sudo dnf install ffmpeg-free`) o da RPM Fusion, quindi il pacchetto lo raccomanda soltanto, e senza di esso funziona tutto tranne la conversione di suoni e registrazioni. Installare: `sudo dnf install ./<file>`; rimuovere: `sudo dnf remove openstentor`. RHEL 9 e precedenti (glibc 2.34) non possono eseguire il file: usa il Flatpak o compila dai sorgenti. RHEL stessa non è stata provata: richiede un abbonamento, e il file è compilato con gli stessi sorgenti e le stesse librerie di quello di AlmaLinux.

### Alpine e postmarketOS

Due pacchetti apk per processore, fatti dall’archivio musl senza ricompilare: `openstentor` e `openstentor-openrc`, il servizio della protezione dal blocco, che si installa con OpenRC. Finché non esiste il repository firmato: `sudo apk add --allow-untrusted ./openstentor-<version>-r0.x86_64.apk ./openstentor-openrc-<version>-r0.x86_64.apk`. Portano con sé `ffmpeg`, `pipewire-tools`, `udisks2`, `xdg-utils` e `zenity`. Avvia il guardiano con `sudo rc-update add openstentor-guard default && sudo rc-service openstentor-guard start`: gira un guardiano per ogni console collegata, e fermare il servizio li lascia in esecuzione finché la console non viene scollegata. La regola udev dà all’utente davanti allo schermo l’accesso alla console con udev (eudev) ed elogind; con il solo mdev può aprirla solo root. Rimuovere: `sudo apk del openstentor-openrc openstentor`. postmarketOS usa gli stessi pacchetti; non provato, la prova gira in Alpine.

### Void, Gentoo, Slackware, Snap

**Void Linux.** `openstentor-<version>_1.<processor>.xbps` (`x86_64` o `aarch64`, e `-musl` per la variante musl), fatto dall’archivio della stessa libc: `xbps-rindex -a ./openstentor-<version>_1.x86_64.xbps && sudo xbps-install --repository=. openstentor`. Porta con sé `ffmpeg`, `pipewire`, `udisks2`, `xdg-utils` e `zenity`, e un servizio runit per il guardiano: `sudo ln -s /etc/sv/openstentor-guard /var/service/`. `packaging/linux/void/srcpkgs/openstentor/template` è il modello per void-packages, non ancora compilato. I pacchetti xbps sono stati provati in un container, senza console.

**Gentoo.** L’overlay è la cartella `packaging/gentoo`: `media-sound/openstentor` si compila dai sorgenti con i crate inclusi (Rust 1.92), `media-sound/openstentor-bin` prende l’archivio della versione. Metti la cartella dove Portage legge un overlay, genera il `Manifest` con `pkgdev manifest` quando la versione è pubblicata, poi `sudo emerge media-sound/openstentor-bin`. Con OpenRC avvia il guardiano con `rc-update add openstentor-guard default`. Non provato: serve l’albero di Portage.

**Slackware.** `openstentor-<version>-x86_64-1_bg.txz`, fatto da `packaging/slackware/openstentor.SlackBuild` dall’archivio glibc. È per Slackware -current: il programma richiede glibc 2.35 e Slackware 15.0 ha la 2.33. `sudo upgradepkg --install-new ./<file>`, poi avvia `/etc/rc.d/rc.openstentor-guard` da `rc.local`. Sono stati provati solo l’installazione, l’aggiornamento e la rimozione, in un’immagine di base senza desktop, e lì il programma non è stato avviato.

**Snap.** `snap/snapcraft.yaml` compila `openstentor_<version>_<arch>.snap`: `sudo snap install --dangerous ./<file>`, poi collega a mano `sudo snap connect openstentor:raw-usb`, altrimenti la console resta irraggiungibile. Il guardiano e la memoria della console non funzionano in uno snap. Pubblicare nello Snap Store richiede un account ed è lasciato al maintainer.

**GNU Guix e Solus** non hanno un pacchetto: entrambi compilano dai sorgenti nel proprio repository, con il proprio Rust, e l’AppImage, il Flatpak e l’archivio vi funzionano già.

## Percorso breve per distribuzione

La tabella installa un file che hai scaricato; non si aggiorna da sola. Se il tuo sistema ha un repository, preferisci quelli qui sopra.

| Distribuzione | Comando |
|--------------|---------|
| Fedora, Nobara, Bazzite (RPM) | `sudo dnf install ./openstentor-<version>-1.fc44.x86_64.rpm` |
| Fedora Silverblue, Kinoite, Bazzite | `rpm-ostree install ./openstentor-<version>-1.fc44.x86_64.rpm`, poi riavvia |
| openSUSE Tumbleweed, Leap | `sudo zypper install --allow-unsigned-rpm ./openstentor-<version>-1.suse.x86_64.rpm` |
| AlmaLinux, Rocky Linux, RHEL, CentOS Stream 10 | `sudo dnf install ./openstentor-<version>-1.el10.x86_64.rpm` |
| Debian, Ubuntu, Mint, Pop!_OS | `sudo apt install ./openstentor_<version>_amd64.deb` (`arm64` su ARM) |
| Arch, Manjaro, EndeavourOS | `sudo pacman -U ./openstentor-<version>-1-x86_64.pkg.tar.zst` (`aarch64` su ARM) |
| NixOS | vedi [Nix](#nix) |
| Qualsiasi altra distribuzione | AppImage: `chmod +x OpenStentor-<version>-x86_64.AppImage && ./OpenStentor-<version>-x86_64.AppImage` |
| Alpine, postmarketOS | `sudo apk add --allow-untrusted ./openstentor-<version>-r0.x86_64.apk ./openstentor-openrc-<version>-r0.x86_64.apk` |
| Immutabili o solo in sandbox | Flatpak, con dei limiti: vedi [Flatpak](#flatpak) |

I pacchetti RPM e deb installano da soli gli strumenti di cui hanno bisogno. L’AppImage, il Flatpak e Nix
(fuori da NixOS) richiedono sul sistema gli strumenti elencati qui sotto.

L’applicazione parla nove lingue. Il cinese richiede nel sistema un carattere con gli ideogrammi han: quasi tutti i desktop ne hanno già uno, e i pacchetti si limitano a suggerirlo. Senza un carattere così, i caratteri cinesi possono comparire come quadratini vuoti: installane uno, per esempio Noto Sans CJK.

## Da una versione con il vecchio nome

Prima della sua prima versione pubblica, l’applicazione si chiamava OpenCaster. <!-- FORMER name -->

1. Installa OpenStentor. I suoi pacchetti rpm, deb e Arch rimuovono da soli un pacchetto con il vecchio nome; su
   Windows il nuovo `.msi` sostituisce quello vecchio. Su macOS, sposta la vecchia applicazione nel cestino.
2. Se la vecchia versione era stata installata a mano, esegui una volta `packaging/linux/remove-former.sh` dall’albero dei sorgenti, prima
   con `sudo` per i file di tutto il sistema e poi senza per quelli della tua cartella personale. Mostra
   l’elenco e chiede conferma. Nel frattempo si possono installare entrambe le versioni: due guardiani che leggono la stessa console non fanno danni.
3. Scollega la console e ricollegala, quando non ti serve: il vecchio guardiano termina lì. Non fermarlo
   mentre la console è collegata.

Al primo avvio OpenStentor copia gli show, le impostazioni e lo stato della vecchia versione, e lascia gli originali
dove sono. Apre gli show, le lavagne e i preset vocali salvati dalla vecchia versione. Un parametro del kernel impostato dal vecchio helper
continua a funzionare: `openstentor-protect` lo riconosce. Due cose non vengono riprese: «Avvia all’accesso», da riattivare
in Impostazioni, e le sorgenti microfono create nella pagina Computer, che continuano a funzionare ma non sono più
elencate (file `60-*.conf` di `~/.config/pipewire/pipewire.conf.d`, da cancellare a mano).

## Strumenti necessari

OpenStentor richiama questi programmi; i pacchetti nativi dipendono da loro.

| Strumento | Pacchetto (Fedora / Debian / Arch) | A cosa serve |
|------|----------------------------------|----------|
| `ffmpeg` | ffmpeg-free o ffmpeg / ffmpeg / ffmpeg | convertire le registrazioni e i suoni dei pad |
| `pw-dump`, `pw-record`, `pw-play` | pipewire-utils / pipewire-bin / pipewire | i dispositivi audio della console e gli indicatori di livello |
| `udisksctl` | udisks2 / udisks2 / udisks2 | montare la memoria della console |
| `zenity` o `kdialog` | zenity o kdialog | finestre di scelta dei file |
| `xdg-open` | xdg-utils | aprire collegamenti e cartelle |

## Accesso alla console (udev)

I pacchetti installano `70-openstentor.rules`, che marca il nodo `hidraw` della console con `uaccess`, così
l’utente connesso può aprirlo senza essere root. Il pacchetto la applica subito, anche a una console
già collegata. Per l’AppImage e il Flatpak, installala una volta a mano:

```
sudo install -Dm644 70-openstentor.rules /etc/udev/rules.d/70-openstentor.rules
sudo udevadm control --reload-rules
```

(il file si trova in `packaging/linux/` dei sorgenti, e in `share/openstentor/udev/` nel Flatpak).

## Protezione dai blocchi

Quando un programma ha parlato con la console, la console segnala ogni cambiamento al computer e aspetta
che la segnalazione venga letta. Se nessuno legge più la sua interfaccia di controllo, aspetta all’infinito: fader e
pulsanti smettono di rispondere finché non la riavvii. Qualcosa deve continuare a leggere.

### Il guardiano

I pacchetti lo installano, e non c’è nulla da configurare: nessun comando, nessun riavvio, nessun parametro di avvio.

1. `openstentor-guard` è un piccolo programma che fa una cosa sola: legge l’interfaccia di controllo di una
   console e butta via tutto. Non vi scrive mai.
2. Una regola udev lo avvia come servizio non appena si collega una console RØDE, qualunque sia il modello e la modalità
   USB: `openstentor-guard@hidraw12.service`, uno per console.
3. Linux dà a ogni programma la sua copia di ciò che la console invia, quindi il guardiano non toglie nulla a
   OpenStentor. Dorme tra una segnalazione e l’altra, senza un timer.
4. Funziona senza alcun potere di root: niente rete, un solo dispositivo, sola lettura.
5. Prima di aprire una console, OpenStentor controlla che un guardiano stia ascoltando proprio quella console, oppure che
   lo faccia il kernel (vedi sotto). Altrimenti non la apre, e dice cosa fare.
6. Il guardiano termina quando la console viene scollegata, e mai prima: un aggiornamento non lo riavvia, e
   rimuovere il pacchetto non lo ferma.

Su cosa si basa, passo per passo: [docs/architecture/freeze-guard.md](architecture/freeze-guard.md).

Per controllarlo:

```
openstentor info                                  # Protection:  active (the guard is listening to the console)
systemctl list-units 'openstentor-guard@*'        # una riga per console, active (running)
```

Per rimuoverlo, rimuovi il pacchetto, poi scollega una volta la console. Per tenere il pacchetto senza il guardiano:
`sudo systemctl mask openstentor-guard@.service`, poi scollega la console e ricollegala. Non fermare
il servizio mentre la console è collegata: se un programma ha parlato con la console, al
cambiamento successivo si blocca.

| Installato da | Guardiano |
|----------------|-------|
| rpm, deb, Arch | sì, anche per una console già collegata |
| modulo NixOS | sì (`freezeProtection`) |
| archivio `openstentor-<version>-linux-<arch>.tar.gz` | `sudo tar -xzf openstentor-*-linux-*.tar.gz -C /`, poi `sudo /usr/libexec/openstentor/openstentor-guard-reload` |
| sorgenti | `just install`, poi `just uninstall` per rimuoverlo |
| apk (Alpine, postmarketOS) | con OpenRC: `rc-update add openstentor-guard default` (vedi sopra) |
| AppImage, Flatpak | no: non possono installare un servizio. Installa accanto a loro l’archivio qui sopra, oppure imposta il parametro del kernel |

### Senza systemd

udev non può avviare un programma che dura nel tempo, quindi tocca al tuo gestore di servizi avviare il guardiano. La via più semplice è il
parametro del kernel qui sotto. Oppure prendi il guardiano dall’archivio ed esegui questo script come servizio che
riparte quando termina, per esempio come `/etc/sv/openstentor-guard/run` con runit, oppure con
`supervisor=supervise-daemon` e `respawn_delay=2` con OpenRC:

```sh
#!/bin/sh
# Protegge la prima console RØDE trovata.
for uevent in /sys/class/hidraw/hidraw*/device/uevent; do
    grep -qs '^HID_ID=0003:000019F7:' "$uevent" || continue
    node=${uevent#/sys/class/hidraw/}
    exec /usr/libexec/openstentor/openstentor-guard "/dev/${node%%/*}"
done
sleep 2
```

OpenStentor riconosce questo guardiano come l’altro. Nessuno l’ha ancora provato su questi sistemi.

### Parametro del kernel

Il kernel può leggere la console da solo. Servono un parametro di avvio e un riavvio. Per un Pro II:

```
usbhid.quirks=0x19f7:0x0094:0x00000400,0x19f7:0x0037:0x00000400,0x19f7:0x0092:0x00000400,0x19f7:0x0078:0x00000400
```

per un Duo:

```
usbhid.quirks=0x19f7:0x0095:0x00000400,0x19f7:0x0050:0x00000400,0x19f7:0x0093:0x00000400,0x19f7:0x0079:0x00000400
```

e per entrambi sullo stesso computer, che si dividono i posti, due modalità USB ciascuno:

```
usbhid.quirks=0x19f7:0x0094:0x00000400,0x19f7:0x0095:0x00000400,0x19f7:0x0037:0x00000400,0x19f7:0x0050:0x00000400
```

Impostare il parametro sostituisce tutto quello che c’era: non usare mai la riga di un modello su un computer che li ha entrambi. Il
guardiano copre ogni modalità di ogni console.

Il kernel accetta **quattro voci in tutto**, tutti i dispositivi insieme. Ignora il resto, e dove `usbhid` è
un modulo (Debian, Ubuntu) un elenco più lungo impedisce l’avvio del driver: tastiere e mouse USB smettono di
funzionare, con o senza il guardiano. Le versioni precedenti di questa pagina ne indicavano da sette a quattordici: se le hai
copiate, esegui l’helper qui sotto prima di riavviare. OpenStentor segnala un elenco di questo tipo. Un secondo `usbhid.quirks` sovrascrive il primo: tienine uno solo.

I quattro ID sono le normali modalità USB del modello. La seconda porta USB, che non accetta comandi, e la
modalità di aggiornamento del firmware sono escluse.

**Nessun pacchetto modifica i parametri di avvio.** Lo fai tu, con la console collegata e un helper che mostra prima
il suo piano:

```
sudo /usr/libexec/openstentor/openstentor-protect            # mostra il piano, non cambia nulla
sudo /usr/libexec/openstentor/openstentor-protect apply      # mostra il piano, chiede, applica
sudo /usr/libexec/openstentor/openstentor-protect undo       # toglie solo le nostre voci
```

Conserva le voci degli altri tuoi dispositivi e lascia alla console i posti rimasti, con il suo ID USB attuale
per primo. Un Pro II e un Duo si dividono i posti, anche quando uno dei due è scollegato. Con quattro altre voci non c’è posto per la console, e lo dice: usa il guardiano.

Riconosce rpm-ostree, grubby, GRUB (`/etc/default/grub`) e systemd-boot (`/etc/kernel/cmdline`),
non fa nulla se è già applicato, non cancella mai un file (i file modificati ricevono una copia `.openstentor.bak`),
e chiede prima di agire (`--yes` per saltare la domanda, `--method` per forzare un rilevamento, `--console
pro-ii` o `--console duo` quando la console non è collegata). Riavvia dopo: il kernel legge il
parametro solo all’avvio, e nient’altro lo applica prima. `openstentor info` indica se la
protezione è attiva, e avvisa quando il prossimo riavvio la farebbe perdere. Lo script è anche nell’albero dei sorgenti
(`packaging/linux/openstentor-protect`), per l’AppImage, il Flatpak e le installazioni manuali.

Parametro e guardiano si possono usare insieme. Se hai il guardiano, puoi togliere il parametro con
`undo`.

## Nix

```
nix run github:BaptGosse/OpenStentor          # per provarlo
nix develop github:BaptGosse/OpenStentor      # shell di sviluppo
```

Su NixOS, aggiungi il flake come input e attiva il modulo. Installa il pacchetto, le regole udev e
il guardiano (disattivalo con `freezeProtection = false`). `kernelParameter = true` aggiunge il parametro del kernel,
per un Pro II, per un Duo con `console = "duo"` o per entrambi con `console = "both"`; le voci di altri dispositivi vanno allora in
`otherQuirks`, non in un secondo `usbhid.quirks`:

```nix
{
  imports = [ openstentor.nixosModules.default ];
  programs.openstentor.enable = true;
}
```

Il flake è bloccato: `flake.lock` fissa la versione di nixpkgs. Il workflow Builds lo compila su x86-64 e ARM64, lo esegue, apre ogni pagina, lo installa e lo rimuove da un profilo, e avvia una macchina virtuale NixOS con il modulo attivo, dove si cercano il programma, la regola udev e l’unità del guardiano.

## Flatpak

Il bundle `OpenStentor-<version>-<processor>.flatpak` è in ogni versione: `flatpak install --user ./OpenStentor-<version>-x86_64.flatpak` (il runtime arriva da Flathub). È compilato offline da `Cargo.lock` con il manifesto `packaging/linux/flatpak/io.github.baptgosse.OpenStentor.yml`. Inviarlo a Flathub spetta al maintainer: `packaging/linux/flatpak/flathub-manifest.sh` produce il manifesto, con l’archivio dei sorgenti della versione, e l’elenco dei crate da consegnare.

Ciò che la sandbox riceve, e nient’altro: `--device=all` (l’unico modo di raggiungere `/dev/hidraw*`, ed espone tutti i dispositivi), la finestra (Wayland o X11 e la scheda grafica), il socket di PipeWire, viste in sola lettura di `/run/openstentor-guard` e `/sys/module/usbhid`, e i servizi di notifica e della barra di sistema. Non ha accesso ai tuoi file, ai dischi USB né al bus di sistema: `flatpak override --user --filesystem=<folder>` le dà una cartella.

Ciò che dentro non funziona: la sandbox non può installare né la regola udev né la protezione dal blocco (falle entrambe sull’host, vedi sopra, poi riavvia il Flatpak), e il runtime non ha `pw-dump`, `pw-record`, `pw-play`, `udisksctl`, `ffmpeg`, `zenity` né `kdialog`. I dispositivi audio della console, registrare e riprodurre, i trasferimenti dalla scheda SD e dalla memoria dei pad, la conversione dei suoni e le finestre di dialogo per i file non sono disponibili. Preferisci un pacchetto nativo o l’AppImage quando puoi. Il bundle è stato provato in una sandbox Flatpak, senza console.

## Compilare dai sorgenti

Rust 1.92 o successivo, più i file di sviluppo di fontconfig e xkbcommon:

```
cargo build --release --locked -p openstentor -p openstentor-device
packaging/linux/stage.sh target/release/openstentor "$PWD/stage" /usr   # facoltativo, dispone i file
```

Il profilo di rilascio usa LTO completa, un’unica unità di generazione del codice e simboli rimossi: il collegamento
richiede da qualche minuto a mezz’ora e circa 7 GB di memoria libera. Per compilazioni locali rapide usa
`cargo build -p openstentor`.

## Aggiornare

Un pacchetto da uno dei nostri repository si aggiorna con il sistema. Con Nix, aggiorna il flake (`nix flake update`) e ricostruisci. Un file installato a mano (rpm, deb, Flatpak, AppImage, archivio, programma di installazione per Windows o macOS) no: installa la versione successiva sopra quella vecchia. I tuoi show e le tue impostazioni restano.

OpenStentor può dirti che è uscita una nuova versione. In Impostazioni, Informazioni, **Cerca una nuova versione** chiede una volta e dà il risultato in una frase: hai l’ultima versione, è uscita una versione, oppure perché non ha potuto cercare. **Controlla una volta al giorno** resta spento finché non lo attivi. Una ricerca è una normale richiesta a `openstentor.baptgosse.eu`, per un file di pochi byte che indica l’ultima versione pubblicata (`https://openstentor.baptgosse.eu/version.json`). Porta il nome `OpenStentor` e nient’altro: né versione, né sistema, né identificatore. Non viene scaricato né installato nulla.

Con l’interruttore attivo, l’applicazione cerca al massimo una volta al giorno, un minuto o più dopo l’avvio, mai durante una registrazione, e dice qualcosa solo quando c’è una nuova versione: una riga discreta, una volta per versione, che «Non ora» nasconde. Se OpenStentor viene da uno dei nostri repository (dnf, zypper, apt o pacman), la riga dice che la nuova versione arriverà dal gestore di pacchetti; altrimenti, Nix compreso, apre la pagina di download. Senza finestra, `openstentor check-update` (o `openstentor --check-update`) stampa il risultato e termina con 0 che ci sia o no una novità, e con un errore solo se non ha potuto cercare. Il Flatpak non ha accesso alla rete e non può cercare: l’ultima versione è nella pagina di download.

## Disinstallare

Usa il tuo gestore di pacchetti (`dnf remove openstentor`, `apt remove openstentor`, `pacman -R openstentor`, `zypper remove openstentor`, `apk del openstentor-openrc openstentor`, `pkg delete openstentor` su FreeBSD). Gli archivi degli altri BSD non hanno un programma di rimozione: cancella i file che `tar -tzf` elenca.
Il guardiano di una console collegata continua finché non la scolleghi, così la console non
si blocca. Se avevi impostato il parametro del kernel, esegui `openstentor-protect undo` prima di rimuovere il pacchetto, oppure
dall’albero dei sorgenti dopo. Preferenze e show restano in `~/.config/openstentor` e
`~/.local/share/openstentor`; rimuovili a mano se vuoi.
