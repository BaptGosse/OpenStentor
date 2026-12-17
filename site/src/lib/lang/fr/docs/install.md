# Installer OpenStentor

**C’est une version bêta (0.3.0).** Les paquets sont publiés, mais peu de choses ont été confirmées sur une vraie console, et les fichiers Windows, macOS et BSD n’ont été ouverts que sur des machines d’essai, sans console. Ne l’utilisez pas pour la première fois pendant une émission en direct, et sauvegardez d’abord vos réglages. Le plus court est le dépôt rpm, deb ou Arch décrit plus bas : OpenStentor se met alors à jour avec le système. Tous les fichiers sont aussi sur la [page des versions](https://github.com/BaptGosse/OpenStentor/releases).

[Windows](#windows), [macOS](#macos), [FreeBSD](#freebsd), [OpenBSD, NetBSD et DragonFly](#openbsd-netbsd-and-dragonfly), ou Linux plus bas. Ce qui fonctionne sur chaque système est dans
[platforms.md](platforms.md).

## Noms de fichiers

Chaque version propose un fichier par système et par processeur. Les noms gardent toujours la même forme, pour qu’un
bouton de téléchargement puisse se calculer à partir du système et du processeur :

| Système | Processeur | Fichier conseillé | Autres fichiers |
|--------|-----------|----------------|-------------|
| Windows 10, 11 | x86-64 | `openstentor-<version>-windows-x86_64.msi` | `openstentor-<version>-windows-setup.exe`, tout processeur ; `openstentor-<version>-windows-x86_64-portable.exe` et `openstentor-<version>-windows-x86_64.zip`, rien à installer |
| Windows 11 | ARM64 | `openstentor-<version>-windows-aarch64.msi` | le même `-windows-setup.exe` ; `-windows-aarch64-portable.exe` et `-windows-aarch64.zip` |
| Windows 10 | x86 32 bits | `openstentor-<version>-windows-i686.msi` | le même `-windows-setup.exe` ; `-windows-i686-portable.exe` et `-windows-i686.zip` |
| Windows 10, 11 | les trois | `openstentor-<version>-windows.msixbundle`, seulement une fois signé | `openstentor-<version>-windows.appinstaller` à côté |
| macOS 12 et suivants | Apple silicon et Intel | `openstentor-<version>-macos-universal.dmg` | |
| FreeBSD 14 | x86-64 | `openstentor-<version>-freebsd14-amd64.pkg` | |
| FreeBSD 14 | ARM64 | `openstentor-<version>-freebsd14-aarch64.pkg` | |
| FreeBSD 15 | x86-64 | `openstentor-<version>-freebsd15-amd64.pkg` | |
| OpenBSD, NetBSD, DragonFly | x86-64 | `openstentor-<version>-openbsd-x86_64.tar.gz` | `-netbsd-` et `-dragonfly-` à la place de `-openbsd-` |
| Linux, glibc 2.35 et suivantes | x86-64 | `OpenStentor-<version>-x86_64.AppImage` | `openstentor_<version>_amd64.deb`, `openstentor-<version>-1.*.x86_64.rpm`, `openstentor-<version>-linux-x86_64.tar.gz`, `openstentor-<version>-1-x86_64.pkg.tar.zst` |
| Linux, glibc 2.35 et suivantes | ARM64 | `OpenStentor-<version>-aarch64.AppImage` | `openstentor_<version>_arm64.deb`, `openstentor-<version>-1.*.aarch64.rpm`, `openstentor-<version>-linux-aarch64.tar.gz`, `openstentor-<version>-1-aarch64.pkg.tar.zst` |
| Linux, glibc 2.35 et suivantes | ARMv7 avec calcul flottant matériel | `openstentor_<version>_armhf.deb` | `openstentor-<version>-linux-armv7.tar.gz` |
| Linux, glibc 2.35 et suivantes | RISC-V 64 | `openstentor_<version>_riscv64.deb` | `openstentor-<version>-linux-riscv64.tar.gz` |
| Linux, glibc 2.35 et suivantes | x86 32 bits | `openstentor_<version>_i386.deb` | `openstentor-<version>-linux-i686.tar.gz` |
| Linux, musl (Alpine 3.24 et suivantes) | x86-64 | `openstentor-<version>-linux-musl-x86_64.tar.gz` | |
| Linux, musl (Alpine 3.24 et suivantes) | ARM64 | `openstentor-<version>-linux-musl-aarch64.tar.gz` | |

`<version>` ne porte pas de `v` au début. Les archives de Linux contiennent un dossier `usr` à décompresser à la racine :
`sudo tar -xzf openstentor-<version>-linux-<processor>.tar.gz -C /`.

## Windows

Windows 10 et 11 sont les seules versions de Windows pour lesquelles OpenStentor est compilé : Rust exige Windows 10 depuis la version 1.78, et le
programme n’a jamais été essayé sur une version plus ancienne.

Trois façons de l’installer, avec le même aspect et le même résultat :

- **Le `.msi`** (conseillé) : ouvrez-le et suivez l’assistant. Il demande le dossier, s’il faut ajouter un raccourci dans le
  menu Démarrer et sur le bureau et la commande `openstentor` aux nouveaux terminaux, et il propose d’ouvrir OpenStentor à la
  fin. Il parle la langue de Windows : anglais, français, allemand, espagnol, italien, néerlandais, russe, chinois
  (simplifié) et danois. Une version plus ancienne, la 0.1.0 comprise, est remplacée et Applications installées ne garde qu’une entrée.
- **Le `-windows-setup.exe`** : un seul fichier pour les trois processeurs. Il choisit le bon MSI, affiche les mêmes pages dans les
  mêmes langues et l’installe. On le désinstalle dans Applications installées, comme le MSI, qui reste la seule entrée.
  Il est environ trois fois plus lourd, car il embarque les trois.

Deux autres ne demandent aucune installation, pour une clé USB ou un ordinateur où l’installation est interdite :

- **Le programme portable**, `openstentor-<version>-windows-<processor>-portable.exe` : un seul fichier, à prendre quand vous ne voulez rien d’autre. Ouvrez-le là où il est. Il garde ses réglages, ses shows, ses enregistrements et son cache dans un dossier `OpenStentor-data` à côté de lui, et n’écrit rien dans `%APPDATA%`, `%LOCALAPPDATA%` ni dans le registre. S’il ne peut pas écrire à cet endroit (disque en lecture seule, Program Files), il le dit et utilise les dossiers habituels. Il ne peut pas démarrer avec Windows, ses notifications portent le nom de Windows PowerShell, et Windows le bloque comme les autres fichiers, car il n’est pas signé (voir plus bas).
- **Le `.zip`** : décompressez-le où vous voulez et ouvrez `OpenStentor.exe` ; il contient aussi le programme en ligne de commande, `bin\openstentor.exe`. Il utilise `%APPDATA%\openstentor` comme le MSI, sauf si un dossier nommé `OpenStentor-data` se trouve à côté de `OpenStentor.exe` : créez-en un pour le rendre portable lui aussi, et le programme en ligne de commande le suit.

Installations silencieuses, pour les scripts et pour un parc d’ordinateurs :

```
msiexec /i openstentor-<version>-windows-x86_64.msi /qn
msiexec /i openstentor-<version>-windows-x86_64.msi /qn DESKTOPSHORTCUT=1 STARTMENUSHORTCUT=0 ADDTOPATH=0 INSTALLFOLDER="D:\OpenStentor"
openstentor-<version>-windows-setup.exe /VERYSILENT /SUPPRESSMSGBOXES /TASKS="desktop,startmenu,path" /DIR="D:\OpenStentor"
msiexec /x openstentor-<version>-windows-x86_64.msi /qn
```

Désinstaller OpenStentor ne supprime jamais vos shows, vos sons et vos réglages : ils restent dans `%APPDATA%\openstentor`, et
l’assistant le dit avant de rien retirer.

Les fichiers ne sont pas encore signés : Windows affiche « Windows protected your PC » ; choisissez « More info », puis « Run anyway ».

**MSIX.** Le `.msixbundle` est le format du Microsoft Store et du bouton « Installer » de Windows 11. Il n’est proposé à
personne tant qu’il n’est pas signé, car Windows refuse un paquet non signé ou signé par un inconnu.
Dès qu’il y a un certificat (secrets `MSIX_CERTIFICATE` et `MSIX_CERTIFICATE_PASSWORD`, variables `MSIX_IDENTITY_NAME`
et `MSIX_PUBLISHER`), le bundle est signé et accompagné d’un `.appinstaller` que le site sert ; un double-clic dessus
installe le bundle et le tient à jour. Dans le Store, c’est Microsoft qui le signe. Ce qui change par rapport au MSI :

| | MSI, setup, zip | MSIX |
|-|-----------------|------|
| Où vit le programme | `C:\Program Files\OpenStentor` | `C:\Program Files\WindowsApps`, en lecture seule |
| Shows, sons, bibliothèque | `%APPDATA%\openstentor` | `Documents\openstentor`, pour que la suppression du paquet les conserve |
| Réglages et caches | `%APPDATA%`, `%LOCALAPPDATA%` | les mêmes dossiers, mais privés au paquet et supprimés avec lui |
| Lancement à l’ouverture de session | clé `Run` du registre | la tâche de démarrage du paquet (Paramètres, Applications, Démarrage) |
| Commande `openstentor` | `PATH` | un alias d’exécution, sans modifier `PATH` |

Au premier lancement, le MSIX copie les shows et la bibliothèque de `%APPDATA%\openstentor` dans `Documents\openstentor`,
et laisse les originaux où ils étaient. Les deux formats peuvent être installés côte à côte ; gardez-en un seul.

La conversion des sons demande ffmpeg : `winget install Gyan.FFmpeg`.

## macOS

Ouvrez le `.dmg` et glissez OpenStentor dans Applications. L’application n’est pas encore notarisée : la première
fois, macOS refuse de l’ouvrir ; allez dans System Settings, Privacy and Security, et choisissez « Open
Anyway ».

Les vumètres écoutent l’audio USB de la console, donc macOS demande l’accès au microphone.
Rien n’est enregistré ni envoyé ; si vous refusez, tout fonctionne sauf les vumètres. La conversion des sons demande
ffmpeg : `brew install ffmpeg`.

## FreeBSD

Prenez le `.pkg` de votre version, 14 ou 15 : un paquet ne s’installe que sur la version pour laquelle il a été fait.

```
sudo pkg add ./openstentor-<version>-freebsd14-amd64.pkg
sudo pkg install libxkbcommon dejavu ffmpeg pipewire
```

Il crée le groupe `openstentor`. Pour joindre une console, chargez le pilote, rejoignez le groupe et laissez la règle lui donner la console. Une console branchée reçoit le groupe d’elle-même ; le script sert pour celles qui étaient là au démarrage de la machine :

```
sudo kldload hidraw
sudo sysrc -f /boot/loader.conf hidraw_load=YES
sudo pw groupmod openstentor -m "$USER"
sudo sysrc openstentor_hidraw_enable=YES
sudo service devd restart
sudo service openstentor_hidraw start
```

Reconnectez-vous pour que le groupe compte. Si OpenStentor dit qu’il n’a pas le droit d’ouvrir la console, les mêmes étapes sont sur sa page. La fenêtre a besoin d’une police, d’une session X11 ou Wayland et de `libxkbcommon` ; la conversion des sons a besoin de ffmpeg et l’écoute préalable de `pw-play`. Le stockage des pads est utilisé quand vous le montez, par exemple `sudo mount -t msdosfs /dev/da0s1 /mnt`, ou quand votre bureau le fait ; OpenStentor ne monte ni ne formate jamais un disque. Essayé dans une machine virtuelle, sans console : [platforms.md](platforms.md#freebsd).

## OpenBSD, NetBSD et DragonFly

Décompressez l’archive à la racine, ce qui place les fichiers dans `/usr/local` : `sudo tar -xzf openstentor-<version>-openbsd-x86_64.tar.gz -C /`. La fenêtre a besoin d’une police, de libxkbcommon et d’une session X11. Ces systèmes n’ouvrent l’interface qu’avec la console simulée (`openstentor --demo`) : ils n’ont pas accès à la console, et [platforms.md](platforms.md#openbsd-netbsd-and-dragonfly) dit pourquoi. Essayé dans une machine virtuelle, sans console.

## Linux

Objectif : du téléchargement à une console connectée en deux minutes. Deux étapes :

1. installer le paquet (chemin court plus bas) ;
2. brancher la console et lancer OpenStentor.

L’AppImage et le Flatpak demandent une troisième étape, voir [Protection contre le blocage](#freeze-protection).

Les paquets sont sur la [page des versions](https://github.com/BaptGosse/OpenStentor/releases). Fedora, Debian, Ubuntu et Arch
ont aussi un [dépôt](#repositories) : ajoutez-le une fois, et le système met ensuite OpenStentor à jour avec le reste.
Chaque fichier figure dans `SHA256SUMS` et porte une attestation de provenance de compilation :

```
sha256sum -c SHA256SUMS --ignore-missing
gh attestation verify <file> --repo BaptGosse/OpenStentor
```

## Dépôts

Deux commandes par système, puis `dnf upgrade`, `apt upgrade` ou `pacman -Syu` maintiennent OpenStentor à jour. Les
dépôts sont signés. La clé du projet a l’empreinte suivante, à comparer avant de lui faire confiance :

```
81F9713FF802032E525D7450016A27829811841F
```

Dans les dépôts, les paquets s’appellent `openstentor`. Les fichiers de dépôt sont petits : l’adresse
et la clé se trouvent dans un paquet, `openstentor-release`, livré avec l’application, si bien qu’un changement
ultérieur d’adresse ou de clé vous parvient avec une mise à jour normale. Pour savoir comment tout cela est construit et publié, voir
[repositories.md](repositories.md).

### Fedora, Nobara, Bazzite et autres systèmes rpm (x86-64, ARM64)

```
sudo dnf config-manager addrepo --from-repofile=https://openstentor.baptgosse.eu/rpm/openstentor.repo
sudo dnf install openstentor
```

`dnf` affiche la clé et son empreinte la première fois et demande de l’importer : comparez-la avec celle ci-dessus.
Avec dnf 4 (Fedora 40 et antérieures, famille Red Hat), la première commande est
`sudo dnf config-manager --add-repo https://openstentor.baptgosse.eu/rpm/openstentor.repo`.
Sur Silverblue, Kinoite et Bazzite :
`sudo curl -fsSLo /etc/yum.repos.d/openstentor.repo https://openstentor.baptgosse.eu/rpm/openstentor.repo && rpm-ostree install openstentor`,
puis redémarrez.

Vérifier la clé sans rien installer :
`curl -fsSL https://openstentor.baptgosse.eu/rpm/openstentor.asc | gpg --show-keys --fingerprint`.

Désinstaller : `sudo dnf remove openstentor openstentor-release`. La clé reste dans la base rpm ; pour la retirer aussi, retrouvez-la
avec `rpm -qa gpg-pubkey --qf '%{NAME}-%{VERSION}-%{RELEASE} %{SUMMARY}\n'` et donnez son nom à `sudo rpm -e`.

### Debian, Ubuntu, Mint, Pop!_OS (amd64, arm64, armhf, riscv64, i386)

```
sudo curl -fsSL --create-dirs -o /etc/apt/keyrings/openstentor.gpg https://openstentor.baptgosse.eu/deb/openstentor.gpg -o /etc/apt/sources.list.d/openstentor.sources https://openstentor.baptgosse.eu/deb/openstentor.sources
sudo apt update && sudo apt install openstentor
```

La clé ne sert que pour ce dépôt (`Signed-By` dans le fichier `.sources`), jamais `apt-key`. `curl` s’installe avec
`sudo apt install curl` s’il manque. Vérifier la clé : `gpg --show-keys --fingerprint /etc/apt/keyrings/openstentor.gpg`.

Désinstaller : `sudo apt purge openstentor openstentor-release`. Si `openstentor-release` n’a jamais été installé, ajoutez
`sudo rm /etc/apt/sources.list.d/openstentor.sources /etc/apt/keyrings/openstentor.gpg`.

### Arch, Manjaro, EndeavourOS (x86-64, ARM64)

```
curl -fsSL https://openstentor.baptgosse.eu/arch/openstentor.asc | sudo pacman-key --add - && sudo pacman-key --lsign-key 81F9713FF802032E525D7450016A27829811841F && sudo pacman -U https://openstentor.baptgosse.eu/arch/openstentor-release.pkg.tar.zst
printf '\n[openstentor]\nInclude = /etc/pacman.d/openstentor-mirrorlist\n' | sudo tee -a /etc/pacman.conf >/dev/null && sudo pacman -Syu openstentor
```

La première commande ne fait confiance qu’à la clé dont vous donnez l’empreinte : elle échoue si la clé téléchargée est une autre.
Un paquet ne pouvant pas modifier `pacman.conf`, ce fichier pointe seulement vers `/etc/pacman.d/openstentor-mirrorlist`, un fichier
que `openstentor-release` possède et met à jour.

Désinstaller : `sudo pacman -Rns openstentor openstentor-release`, supprimez les deux lignes `[openstentor]` de
`/etc/pacman.conf`, puis `sudo pacman-key --delete 81F9713FF802032E525D7450016A27829811841F`.

### Autres distributions

AppImage, archives, Nix et Flatpak : voir les sections suivantes.

## Chemin court par distribution

Ce tableau installe un fichier que vous avez téléchargé ; il ne se met pas à jour tout seul. Préférez les dépôts ci-dessus quand votre système en a un.

| Distribution | Commande |
|--------------|---------|
| Fedora, Nobara, Bazzite (RPM) | `sudo dnf install ./openstentor-<version>-1.*.rpm` |
| Fedora Silverblue, Kinoite, Bazzite | `rpm-ostree install ./openstentor-<version>-1.*.rpm`, puis redémarrer |
| Debian, Ubuntu, Mint, Pop!_OS | `sudo apt install ./openstentor_<version>_amd64.deb` (`arm64` sur ARM) |
| Arch, Manjaro, EndeavourOS | `sudo pacman -U ./openstentor-<version>-1-x86_64.pkg.tar.zst` (`aarch64` sur ARM) |
| NixOS | voir [Nix](#nix) |
| Toute autre distribution | AppImage : `chmod +x OpenStentor-<version>-x86_64.AppImage && ./OpenStentor-<version>-x86_64.AppImage` |
| Alpine, postmarketOS | `sudo apk add fontconfig libxkbcommon mesa-gles ffmpeg pipewire-tools udisks2 xdg-utils zenity`, puis décompresser l’archive `linux-musl` |
| Système immuable ou limité aux bacs à sable | Flatpak, avec des limites : voir [Flatpak](#flatpak) |

Le RPM et le deb installent d’eux-mêmes les outils dont ils ont besoin. L’AppImage, le Flatpak et Nix
(hors NixOS) demandent les outils listés plus bas sur l’hôte.

L’application parle neuf langues. Le chinois demande une police avec les caractères han sur le système : la plupart des bureaux en ont déjà une, et les paquets ne font que la suggérer. Sans police de ce genre, les caractères chinois peuvent s’afficher comme des carrés vides : installez-en une, par exemple Noto Sans CJK.

## Depuis une version sous l’ancien nom

L’application s’appelait OpenCaster avant sa première version publique. <!-- FORMER name -->

1. Installez OpenStentor. Ses paquets rpm, deb et Arch retirent d’eux-mêmes un paquet de l’ancien nom ; sous
   Windows, le nouveau `.msi` remplace l’ancien. Sous macOS, mettez l’ancienne application à la corbeille.
2. Si l’ancienne version avait été installée à la main, lancez `packaging/linux/remove-former.sh` depuis l’arborescence des sources, une fois
   avec `sudo` pour les fichiers de tout le système et une fois sans pour ceux de votre dossier personnel. Le script montre la
   liste et demande confirmation. Les deux peuvent rester installées en attendant : deux gardes qui lisent la même console ne gênent personne.
3. Débranchez la console puis rebranchez-la, quand vous n’en avez pas besoin : l’ancienne garde s’arrête alors. Ne l’arrêtez pas
   pendant que la console est branchée.

Au premier lancement, OpenStentor copie les shows, les réglages et l’état de l’ancienne version, et laisse les originaux
où ils sont. Il ouvre les shows, les tableaux et les préréglages de voix qu’elle a enregistrés. Un paramètre du noyau posé par l’ancien assistant
continue de fonctionner : `openstentor-protect` le reconnaît. Deux choses ne sont pas reprises : « Démarrer à l’ouverture de session », à réactiver
dans Réglages, et les sources de microphone créées sur la page Ordinateur, qui continuent de fonctionner mais ne sont plus
listées (fichiers `60-*.conf` de `~/.config/pipewire/pipewire.conf.d`, à supprimer à la main).

## Outils d’exécution

OpenStentor appelle ces programmes ; les paquets natifs en dépendent.

| Outil | Paquet (Fedora / Debian / Arch) | Sert à |
|------|----------------------------------|----------|
| `ffmpeg` | ffmpeg-free ou ffmpeg / ffmpeg / ffmpeg | convertir les enregistrements et les sons des pads |
| `pw-dump`, `pw-record`, `pw-play` | pipewire-utils / pipewire-bin / pipewire | les périphériques audio de la console et les vumètres |
| `udisksctl` | udisks2 / udisks2 / udisks2 | monter le stockage de la console |
| `zenity` ou `kdialog` | zenity ou kdialog | les boîtes de dialogue de fichiers |
| `xdg-open` | xdg-utils | ouvrir les liens et les dossiers |

## Accès à la console (udev)

Les paquets installent `70-openstentor.rules`, qui marque le nœud `hidraw` de la console avec `uaccess`, pour que
l’utilisateur connecté puisse l’ouvrir sans être root. Le paquet l’applique aussitôt, y compris à une console
déjà branchée. Pour l’AppImage et le Flatpak, installez-la une fois à la main :

```
sudo install -Dm644 70-openstentor.rules /etc/udev/rules.d/70-openstentor.rules
sudo udevadm control --reload-rules
```

(le fichier est dans `packaging/linux/` des sources, et sous `share/openstentor/udev/` dans le Flatpak).

## Protection contre le blocage

Dès qu’un programme a parlé à la console, celle-ci signale chaque changement à l’ordinateur et attend
que le signalement soit lu. Si plus rien ne lit son interface de contrôle, elle attend indéfiniment : les faders et
les boutons ne répondent plus jusqu’à son redémarrage. Il faut que quelque chose continue de lire.

### La garde

Les paquets l’installent, et il n’y a rien à régler : ni commande, ni redémarrage, ni paramètre de démarrage.

1. `openstentor-guard` est un petit programme qui ne fait qu’une chose : il lit l’interface de contrôle d’une
   console et jette tout. Il n’y écrit jamais.
2. Une règle udev le démarre comme un service dès qu’une console RØDE est branchée, quels que soient son modèle et son mode
   USB : `openstentor-guard@hidraw12.service`, un par console.
3. Linux donne à chaque programme sa propre copie de ce que la console envoie : la garde ne prend donc rien
   à OpenStentor. Elle dort entre deux signalements, sans minuteur.
4. Elle tourne sans aucun des pouvoirs de root : pas de réseau, un seul périphérique, en lecture seule.
5. Avant d’ouvrir une console, OpenStentor vérifie qu’une garde écoute précisément cette console, ou que le
   noyau le fait (voir plus bas). Sinon, il ne l’ouvre pas et dit quoi faire.
6. La garde s’arrête quand la console est débranchée, et jamais avant : une mise à jour ne la redémarre pas, et
   retirer le paquet ne l’arrête pas.

Ce sur quoi elle repose, moment par moment : [docs/architecture/freeze-guard.md](architecture/freeze-guard.md).

Pour la vérifier :

```
openstentor info                                  # Protection:  active (the guard is listening to the console)
systemctl list-units 'openstentor-guard@*'        # une ligne par console, « active (running) »
```

Pour la retirer, retirez le paquet, puis débranchez une fois la console. Pour garder le paquet sans la garde :
`sudo systemctl mask openstentor-guard@.service`, puis débranchez la console et rebranchez-la. N’arrêtez pas
le service pendant que la console est branchée : si un programme a parlé à la console, elle se fige au
changement suivant.

| Installé depuis | Garde |
|----------------|-------|
| rpm, deb, Arch | oui, y compris pour une console déjà branchée |
| module NixOS | oui (`freezeProtection`) |
| archive `openstentor-<version>-linux-<arch>.tar.gz` | `sudo tar -xzf openstentor-*-linux-*.tar.gz -C /`, puis `sudo /usr/libexec/openstentor/openstentor-guard-reload` |
| sources | `just install`, puis `just uninstall` pour la retirer |
| AppImage, Flatpak | non : ils ne peuvent pas installer de service. Installez l’archive ci-dessus à côté, ou posez le paramètre du noyau |

### Sans systemd

udev ne peut pas lancer un programme durable : c’est donc à votre gestionnaire de services de démarrer la garde. Le plus simple est le
paramètre du noyau ci-dessous. Ou bien prenez la garde dans l’archive et lancez ce script comme un service qui
redémarre quand il s’arrête, par exemple comme `/etc/sv/openstentor-guard/run` avec runit, ou avec
`supervisor=supervise-daemon` et `respawn_delay=2` avec OpenRC :

```sh
#!/bin/sh
# Garde la première console RØDE trouvée.
for uevent in /sys/class/hidraw/hidraw*/device/uevent; do
    grep -qs '^HID_ID=0003:000019F7:' "$uevent" || continue
    node=${uevent#/sys/class/hidraw/}
    exec /usr/libexec/openstentor/openstentor-guard "/dev/${node%%/*}"
done
sleep 2
```

OpenStentor reconnaît cette garde comme l’autre. Personne ne l’a encore essayée sur ces systèmes.

### Paramètre du noyau

Le noyau peut lire la console lui-même. Cela demande un paramètre de démarrage et un redémarrage. Pour une Pro II :

```
usbhid.quirks=0x19f7:0x0094:0x00000400,0x19f7:0x0037:0x00000400,0x19f7:0x0092:0x00000400,0x19f7:0x0078:0x00000400
```

pour une Duo :

```
usbhid.quirks=0x19f7:0x0095:0x00000400,0x19f7:0x0050:0x00000400,0x19f7:0x0093:0x00000400,0x19f7:0x0079:0x00000400
```

et pour les deux sur un même ordinateur, qui se partagent les places, deux modes USB chacune :

```
usbhid.quirks=0x19f7:0x0094:0x00000400,0x19f7:0x0095:0x00000400,0x19f7:0x0037:0x00000400,0x19f7:0x0050:0x00000400
```

Poser le paramètre remplace tout l’existant : n’utilisez jamais la ligne d’un modèle sur un ordinateur qui a les deux. La
garde couvre chaque mode de chaque console.

Le noyau retient **quatre entrées en tout**, tous périphériques confondus. Il ignore le reste, et là où `usbhid` est
un module (Debian, Ubuntu), une liste plus longue empêche le pilote de démarrer : les claviers et les souris USB cessent de
fonctionner, avec ou sans la garde. Les versions précédentes de cette page donnaient de sept à quatorze entrées : si vous
les avez copiées, lancez l’assistant ci-dessous avant de redémarrer. OpenStentor avertit en présence d’une telle liste. Un second `usbhid.quirks` écrase le premier : n’en gardez qu’un.

Les quatre identifiants sont les modes USB normaux du modèle. Le second port USB, qui n’accepte aucune commande, et le
mode de mise à jour du micrologiciel sont laissés de côté.

**Aucun paquet ne modifie les paramètres de démarrage.** C’est à vous de le faire, console branchée, avec un assistant qui montre
d’abord son plan :

```
sudo /usr/libexec/openstentor/openstentor-protect            # montre le plan, ne change rien
sudo /usr/libexec/openstentor/openstentor-protect apply      # montre le plan, demande, applique
sudo /usr/libexec/openstentor/openstentor-protect undo       # retire seulement les entrées d’OpenStentor
```

Il conserve les entrées de vos autres périphériques et donne à la console les places restantes, son identifiant USB actuel
en premier. Une Pro II et une Duo se les partagent, même quand l’une des deux est débranchée. Avec quatre autres entrées, il n’y a plus de place pour la console, et l’assistant le dit : utilisez la garde.

Il détecte rpm-ostree, grubby, GRUB (`/etc/default/grub`) et systemd-boot (`/etc/kernel/cmdline`),
ne fait rien si c’est déjà appliqué, ne supprime jamais de fichier (les fichiers modifiés gardent une copie `.openstentor.bak`),
et demande avant d’agir (`--yes` pour passer la question, `--method` pour forcer une détection, `--console
pro-ii` ou `--console duo` quand la console n’est pas branchée). Redémarrez ensuite : le noyau ne lit le
paramètre qu’au démarrage, et rien ne l’applique avant. `openstentor info` indique si la
protection est active, et prévient quand le prochain redémarrage la ferait perdre. Le script se trouve aussi dans l’arborescence
des sources (`packaging/linux/openstentor-protect`), pour l’AppImage, le Flatpak et les installations manuelles.

Le paramètre et la garde peuvent s’utiliser ensemble. Si vous avez la garde, vous pouvez retirer le paramètre avec
`undo`.

## Nix

```
nix run github:BaptGosse/OpenStentor          # pour l’essayer
nix develop github:BaptGosse/OpenStentor      # environnement de développement
```

Sur NixOS, ajoutez le flake comme entrée et activez le module. Il installe le paquet, les règles udev et
la garde contre le blocage (désactivez-la avec `freezeProtection = false`). `kernelParameter = true` ajoute le paramètre
du noyau, pour une Pro II, pour une Duo avec `console = "duo"` ou pour les deux avec `console = "both"` ; les entrées d’autres périphériques vont alors dans
`otherQuirks`, pas dans un second `usbhid.quirks` :

```nix
{
  imports = [ openstentor.nixosModules.default ];
  programs.openstentor.enable = true;
}
```

## Flatpak

Le manifeste est `packaging/linux/flatpak/io.github.baptgosse.OpenStentor.yml`. Pour l’instant, il se construit en local
(la liste des crates est générée, pas versionnée) :

```
git clone https://github.com/flatpak/flatpak-builder-tools
packaging/linux/flatpak/generate-sources.sh flatpak-builder-tools/cargo/flatpak-cargo-generator.py
cd packaging/linux/flatpak
flatpak-builder --user --install --force-clean build-dir io.github.baptgosse.OpenStentor.yml
```

Ce que le bac à sable accorde : `--device=all` (le seul moyen d’atteindre `/dev/hidraw*`, et il expose tous les
périphériques), Wayland/X11, le GPU, le socket PipeWire, le bus système UDisks2 et `/run/media`.

Ce qui ne fonctionne pas : le bac à sable ne peut installer ni la règle udev ni la garde contre le blocage (faites les deux sur l’hôte,
voir plus haut ; relancez le Flatpak après avoir installé la garde), et l’environnement d’exécution n’a pas `pw-dump`, `pw-record`, `pw-play`, `udisksctl`,
`ffmpeg`, `zenity` ni `kdialog` : la capture et la lecture audio, l’import des enregistrements et les boîtes de dialogue
qui s’appuient sur ces outils sont donc indisponibles. Préférez un paquet natif ou l’AppImage quand vous le pouvez.

## Compiler depuis les sources

Rust 1.92 ou plus récent, plus les fichiers de développement de fontconfig et de xkbcommon :

```
cargo build --release --locked -p openstentor -p openstentor-device
packaging/linux/stage.sh target/release/openstentor "$PWD/stage" /usr   # facultatif, dispose les fichiers
```

Le profil de publication utilise la LTO complète, une seule unité de génération de code et des symboles retirés : l’édition de liens
prend de quelques minutes à une demi-heure et demande environ 7 Go de mémoire libre. Pour des compilations locales rapides, utilisez
`cargo build -p openstentor`.

## Désinstaller

Utilisez votre gestionnaire de paquets (`dnf remove openstentor`, `apt remove openstentor`, `pacman -R openstentor`, `pkg delete openstentor` sous FreeBSD). Les archives des autres BSD n’ont pas de désinstallateur : supprimez les fichiers que `tar -tzf` liste.
La garde d’une console branchée continue jusqu’à ce que vous la débranchiez, pour que la console ne
se fige pas. Si vous aviez posé le paramètre du noyau, lancez `openstentor-protect undo` avant de retirer le paquet, ou
depuis l’arborescence des sources ensuite. Les préférences et les shows restent dans `~/.config/openstentor` et
`~/.local/share/openstentor` ; supprimez-les à la main si vous le souhaitez.
