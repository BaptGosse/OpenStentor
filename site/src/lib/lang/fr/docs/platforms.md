# Systèmes et processeurs

La même application et les mêmes pages partout. Ce qui diffère tient à ce que chaque système permet à un
programme de faire, et c’est détaillé ici.

Le workflow `Builds` compile et empaquette chaque ligne du premier tableau. Compiler ne prouve rien
sur la console : jusqu’ici, seul Linux sur x86-64 a été essayé avec une vraie console. Tout le reste attend
les vérifications de [tests/15-platforms.md](tests/15-platforms.md).

## Cibles

| Système | Processeur | Cible Rust | Comment il est construit |
|--------|-----------|-------------|-----------------|
| Linux, glibc 2.35 | x86-64 | `x86_64-unknown-linux-gnu` | nativement sur Ubuntu 22.04 |
| Linux, glibc 2.35 | ARM64 | `aarch64-unknown-linux-gnu` | nativement sur Ubuntu 22.04 pour ARM |
| Linux, glibc 2.35 | ARMv7, calcul flottant matériel | `armv7-unknown-linux-gnueabihf` | compilation croisée, lancé sous QEMU |
| Linux, glibc 2.35 | RISC-V 64 | `riscv64gc-unknown-linux-gnu` | compilation croisée, lancé sous QEMU |
| Linux, glibc 2.35 | x86 32 bits avec SSE2 | `i686-unknown-linux-gnu` | compilation croisée, lancé sur la machine de construction |
| Linux, musl | x86-64 et ARM64 | celle d’Alpine | nativement dans Alpine 3.24 |
| Linux, openSUSE Leap 16.0 et Tumbleweed | x86-64 et ARM64 | `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu` | rpm construit dans un conteneur Leap 16.0, essayé dans des conteneurs Leap et Tumbleweed, sans console |
| Linux, RHEL 10 et sa famille | x86-64 et ARM64 | `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu` | rpm construit dans un conteneur AlmaLinux 10, essayé dans des conteneurs AlmaLinux, Rocky Linux et CentOS Stream, sans console |
| Linux, Alpine 3.24 (apk) | x86-64 et ARM64 | celle d’Alpine | apk fait à partir de la version musl, essayé dans un conteneur Alpine, sans console |
| NixOS, Nix | x86-64 et ARM64 | `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu` | construit par Nix depuis `flake.nix`, essayé sur une machine Nix et dans une machine virtuelle NixOS, sans console |
| Flatpak | x86-64 et ARM64 | `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu` | construit dans le bac à sable Flatpak à partir de `Cargo.lock`, essayé dans ce bac à sable, sans console |
| Linux, Void (xbps) | x86-64 et ARM64 | `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu` | xbps fait à partir des archives glibc et musl, essayé dans des conteneurs Void, sans console |
| Linux, Slackware -current | x86-64 | `x86_64-unknown-linux-gnu` | SlackBuild qui reconditionne l’archive glibc (Slackware -current), seulement installé, mis à jour et supprimé dans un conteneur |
| Linux, Gentoo | x86-64 et ARM64 | `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu` | overlay avec un ebuild source et un ebuild binaire, pas essayé |
| Snap | x86-64 et ARM64 | `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu` | recette snapcraft construite sur GitHub, installée et lancée sur la machine, sans console |
| Windows 10 et 11 | x86-64 | `x86_64-pc-windows-msvc` | sur Windows Server 2025 |
| Windows 11 | ARM64 | `aarch64-pc-windows-msvc` | compilation croisée sur Windows Server 2025 |
| Windows 10 | x86 32 bits | `i686-pc-windows-msvc` | compilation croisée sur Windows Server 2025 |
| macOS 12 et suivants | Apple silicon et Intel | les deux dans une seule application | sur macOS 15 |
| FreeBSD 14 et 15 | x86-64 | `x86_64-unknown-freebsd` | dans une machine virtuelle de chaque version, en `.pkg` |
| FreeBSD 14 | ARM64 | `aarch64-unknown-freebsd` | compilation croisée sur Linux, installé dans une machine virtuelle ARM64 |
| OpenBSD 8.0, NetBSD 11.1, DragonFly 6.4 | x86-64 | `x86_64-unknown-openbsd`, `-netbsd`, `-dragonfly` | dans une machine virtuelle, en archive ; un échec ici n’arrête rien d’autre |
| Linux | POWER, IBM Z (big-endian) | `powerpc64le-`, `s390x-unknown-linux-gnu` | vérifié par le compilateur seulement, pas de paquet |

Aucun code ne dépend de SSE, de NEON ni de l’ordre des octets en mémoire. Les processeurs 32 bits ont besoin des
instructions atomiques 64 bits, que possèdent ARMv7 et tous les x86 depuis le Pentium ; ARMv6 (Raspberry Pi 1 et Zero) n’est
pas pris en charge.

## Ce qui marche où

« Écrit » signifie que le code existe et compile, et qu’il n’a jamais été essayé avec une console.

| | Linux | Windows | macOS | BSD |
|-|-------|---------|-------|-----|
| Console : faders, pads, réglages, shows | fonctionne | écrit | écrit | FreeBSD : écrit. Les autres : pas d’accès à la console, la démo fonctionne |
| Branchement et débranchement | signalés par le système | cherchés chaque seconde | cherchés chaque seconde | FreeBSD : cherchés toutes les deux secondes. Les autres : non |
| Protection contre le blocage | garde ou noyau, vérifié avant l’ouverture | voir [plus bas](#freeze-protection) | voir plus bas | FreeBSD : voir plus bas. Les autres : pas de console |
| Plusieurs consoles | oui | oui, stockage refusé tant que deux sont connectées | comme Windows | FreeBSD : oui, stockage refusé tant que deux sont connectées. Les autres : non |
| Stockage des pads et carte SD | udisks | écrit | écrit | FreeBSD : le stockage des pads quand il est monté, pas la carte. Les autres : non |
| Vumètres | PipeWire | WASAPI, écrit | Core Audio, écrit | non |
| Enregistrement du son de la console sur l’ordinateur | PipeWire | non | non | non |
| Lecture des enregistrements | `pw-play` | l’application elle-même | l’application elle-même | `pw-play` s’il est installé |
| Écoute préalable | `pw-play` | l’application elle-même | `afplay` | `pw-play` s’il est installé |
| Déplacement des applications entre les voies de la console | oui | réglages de Windows seulement | non proposé par macOS | non |
| Sources combinées | oui | non | non | non |
| Liaisons MIDI | ALSA | WinMM, écrit | Core MIDI, écrit | non |
| Socket d’automatisation, instance unique | socket Unix | tube nommé | socket Unix | socket Unix |
| WebSocket et OSC | oui | oui | oui | oui |
| Boîte de dialogue de fichiers | zenity ou kdialog | Windows | macOS | zenity ou kdialog |
| Corbeille | freedesktop | Corbeille | Corbeille | freedesktop |
| Lancement à l’ouverture de session | entrée de bureau | clé de registre `Run` | agent de lancement | entrée de bureau |
| Icône dans la zone de notification, pour rester ouvert sans fenêtre | oui | non | non | non |
| Notifications du bureau | le service du bureau | un toast fabriqué par PowerShell, sans bouton | `osascript`, sans bouton | le service du bureau |
| Raccourcis clavier globaux | le portail GlobalShortcuts, là où le bureau l’a | aucun : la page donne la commande à associer | aucun : la page donne la commande à associer | le portail GlobalShortcuts, là où le bureau l’a |
| Sons joués par un pad | `pw-play`, sur la sortie habituelle ou une voie de la console | l’application elle-même | `afplay` | `pw-play` s’il est installé |
| Raccourcis clavier pressés par un pad | le portail RemoteDesktop, là où le bureau l’a | aucun : la page le dit | aucun : la page le dit | le portail RemoteDesktop, là où le bureau l’a |
| Conversion des sons | ffmpeg | ffmpeg | ffmpeg | ffmpeg |

## Protection contre le blocage

Une fois la session ouverte, la console envoie ses mises à jour et attend que l’ordinateur les prenne. Si
plus rien ne lit, ses faders et ses boutons ne répondent plus jusqu’à son redémarrage.

Sous Linux, cela a été observé. Une petite garde installée par les paquets continue de lire, ou bien le noyau lui-même grâce à
un paramètre de démarrage ; OpenStentor vérifie, pour chaque console, que l’un des deux le fait avant de l’ouvrir
([install.md](install.md#freeze-protection)).

Sous Windows et macOS :

- connu : l’application officielle y tourne et peut être fermée, et aucun des deux systèmes n’a de réglage comme
  celui de Linux ;
- inconnu : si le système continue de lire une interface définie par le fabricant qu’aucun programme n’a ouverte.
  Ni Microsoft ni Apple ne le documentent, et cela n’a pas été essayé ;
- ce que fait OpenStentor : la première connexion lance un lecteur qui reste jusqu’au débranchement de la console
  ou jusqu’à la fermeture d’OpenStentor. Reconnecter, envoyer des sons ou changer de show ne laisse jamais la console sans
  lecteur. Quitter la laisse sans lecteur, comme quitter l’application officielle.

La vérification E15-30 tranchera la question. Si la console se fige après la fermeture d’OpenStentor, le remède est de laisser
OpenStentor ouvert.

Sous FreeBSD, `hidraw(4)` ne lit le tuyau d’interruption que tant que son nœud est ouvert, et une seconde ouverture est refusée (`EBUSY`). On n’y a pas observé si la console se fige quand plus rien ne la lit. OpenStentor fait comme sous Windows et macOS : la première connexion lance un lecteur qui reste jusqu’à ce que la console soit débranchée ou qu’OpenStentor quitte, si bien qu’aucun autre programme ne peut ouvrir le nœud entre-temps. La vérification E15-72 tranche la question.

## Stockage de la console

La console prête son stockage de pads et sa carte SD comme des disques USB. OpenStentor les reconnaît à leur
identité et à leurs dossiers, et ne touche jamais à un autre disque.

- Linux : `lsblk` et `udisksctl`.
- Windows : le disque est trouvé par WMI. Il est ensuite verrouillé et démonté avec les commandes de volume
  documentées, qui échouent quand un programme a encore un fichier ouvert. OpenStentor n’utilise pas « Éjecter » : le
  stockage fait partie du même périphérique USB que l’interface de contrôle et la carte son, et Windows
  les couperait tous. Cela passe par Windows PowerShell ; un ordinateur dont la stratégie interdit
  `Add-Type` (mode de langage contraint, Windows en mode S) ne peut pas faire de transferts.
- FreeBSD : `geom disk list` et `mount -p` ; voir [BSD](#bsd).
- macOS : `diskutil`, et `system_profiler` pour l’identité USB de chaque disque. Quand il ne dit rien, la carte
  SD n’est reconnue que par son nom et son dossier.

La console ne reprend jamais son stockage tant que cet ordinateur s’en sert : OpenStentor le démonte d’abord,
y compris quand une exécution précédente ou le système l’a monté, et demande quand il n’y arrive pas. macOS monte la carte SD en
écriture ; OpenStentor la remonte en lecture seule avant de la lire. Windows ne le peut pas : la carte y reste
accessible en écriture aux autres programmes pendant une copie, et OpenStentor ne fait que la lire.

Avec deux consoles connectées, Windows et macOS refusent tout stockage tant qu’il n’y a pas été essayé : voir
[architecture/consoles.md](architecture/consoles.md#what-each-system-provides).

### Éjecter la carte SD

Quand la carte est prêtée à l’ordinateur et qu’aucune copie ne tourne, la page Enregistrements propose « Éjecter la carte ». Seule la carte SD peut être éjectée, jamais le stockage des pads. Linux : `udisksctl unmount` puis `udisksctl power-off` ; quand le système répond « occupé », OpenStentor nomme les programmes qui ont un fichier sur la carte. macOS : `diskutil eject`. Windows : le verbe « Éjecter » du Shell, puis une attente de dix secondes. La carte est ensuite rendue à la console, et rien n’est jamais écrit sur la carte.

### Santé de la carte

La ligne au-dessus des enregistrements dit combien de place reste et, quand l’ordinateur a la carte, ce qu’il peut lire sans écrire : le système de fichiers, la taille de la partition, le verrou et les indicateurs « mal fermé » et « erreurs » du secteur de démarrage. Ce secteur n’est lu que si le système laisse l’utilisateur lire le disque et qu’aucun programme n’a la carte montée en écriture ; sinon la ligne s’appuie sur ce que dit la console. Les tailles sont comparées avec une tolérance de 15 %.

## Vumètres

Sous Linux, la carte son donne l’identifiant USB du produit et la disposition des voies. Windows et macOS ne donnent qu’un
nom : la console est donc reconnue à `RODECaster` dans ce nom, le périphérique de chat mis de côté. Avec le périphérique
multipiste à 20 voies, chaque fader a son vumètre ; avec le périphérique stéréo, seul le mixage principal en a. Le
périphérique multipiste de Windows pourrait demander le pilote officiel ; cela n’a pas été vérifié.

macOS demande à l’utilisateur avant qu’une application puisse écouter un périphérique audio.

## Son des applications

- Linux : OpenStentor déplace les applications par PipeWire.
- Windows : l’utilisateur peut donner à chaque application sa propre sortie dans Settings, System, Sound, Volume mixer,
  et Windows s’en souvient. Aucune interface documentée ne permet à un programme de le faire.
- macOS : une seule sortie pour tout l’ordinateur. Seules les applications qui ont leurs propres réglages de son peuvent utiliser
  un autre périphérique. Il faudrait un pilote de son virtuel pour aller plus loin ; OpenStentor n’en installe pas.

`openstentor_computer::system::ROUTING` contient ces explications, les étapes et l’adresse de la page
de réglages, pour que la page Ordinateur les affiche.

## Voies proposées aux autres logiciels

Sous Windows et macOS, le pilote de RØDE donne les voies de la console comme des périphériques. Sous Linux, l’interrupteur « Proposer chaque voie aux autres logiciels » (page Ordinateur, en bas de Canaux virtuels) crée un micro virtuel pour le mixage principal et pour chaque fader qui porte une source, nommé par exemple « RØDECaster: Alice », avec un processus `pw-loopback` chacun ; il faut `pw-loopback`. Écrit, pas encore essayé dans OBS ni dans une station audio.

### Canaux virtuels

Un [canal virtuel](https://github.com/BaptGosse/OpenStentor/blob/main/docs/virtual-channels.md) proposé est une source à part, qui ne dépend pas de l’interrupteur ci-dessus. Windows et macOS ne laissent qu’un pilote ajouter un micro, et OpenStentor n’en installe aucun : toutes les deux secondes, il cherche un câble virtuel (CABLE Input, BlackHole, Loopback Audio, Soundflower) et y joue chaque voie proposée ; l’autre logiciel choisit l’autre côté du câble. Le câble doit tourner à 48 kHz. Écrit sans ordinateur Windows ni macOS, jamais essayé.

## Dessin de la fenêtre

La carte graphique dessine la fenêtre avec OpenGL (ES 2.0 suffit). Quand elle n’y arrive pas, OpenStentor redémarre
de lui-même avec le moteur de rendu logiciel. Choisissez-le directement sur une vieille carte graphique, dans une machine
virtuelle, par un bureau à distance, ou là où OpenGL est lui-même émulé, ce qui est plus lent que le moteur de rendu
logiciel :

```
openstentor --renderer software
```

`--renderer gpu` interdit le repli. La variable `SLINT_BACKEND` (`winit-software`,
`winit-femtovg`) fait la même chose et désactive le repli automatique.

## BSD

Chaque fichier BSD a été essayé dans une machine virtuelle, sans console : installé, lancé avec `--version`, toutes les pages dessinées avec la console simulée et sans carte graphique, mis à jour et retiré (`.github/workflows/bsd.yml`). Aucun BSD n’a vu une vraie console.

### FreeBSD

La console passe par `hidraw(4)`, lu dans `sys/dev/hid/hidraw.c` de FreeBSD 15.

- Le module `hidraw` doit être chargé (`kldload hidraw`). Le noyau de 14.2 et suivants contient la partie USB de la pile HID (`usbhid`) ; les versions antérieures n’ont pas été regardées.
- `/dev/hidrawN` ne s’ouvre qu’une fois (une seconde ouverture donne `EBUSY`) et appartient à root, groupe `operator`, mode 0600. Le paquet crée le groupe `openstentor`, et une règle `devd` lui donne les nœuds du fabricant `19f7`. Un script fait de même pour les nœuds présents au démarrage de la machine ([install.md](install.md#freebsd)).
- Les rapports sont lus et écrits comme sous Linux : un `read(2)` par rapport, et le premier octet d’une écriture est le numéro du rapport. Les écritures vers la console sont celles de Linux, par le même code, dans le même ordre et au même rythme.
- FreeBSD refuse une écriture avant de l’envoyer quand elle a plus d’octets que n’en contient le rapport de sortie (`ENOBUFS`) ou quand l’interface n’a pas de tuyau d’interruption en sortie (`ENODEV`) ; il ne se rabat pas sur un transfert de contrôle comme le fait Linux. Rien n’arrive alors à la console, et OpenStentor le dit.
- Les consoles viennent de l’arbre des périphériques (`sysctl dev.hidraw dev.hidbus dev.usbhid`) : identifiant USB, numéro de série, version et port. Le descripteur de rapport n’est pas lu, ce qui demande un `ioctl` : seuls les identifiants USB du tableau sont reconnus, et un périphérique USB qui montre plusieurs interfaces HID est refusé au lieu d’être deviné. Les nœuds de `/dev` sont regardés toutes les deux secondes. Le débranchement termine les lectures par `EIO` ; OpenStentor se reconnecte quand la console revient.
- Stockage des pads : utilisé quand il est monté, par vous (`mount -t msdosfs`) ou par votre bureau. OpenStentor ne monte jamais de disque, n’en formate jamais, et ne démonte que le volume qui lui a été donné (`umount`, qui demande le droit de le faire). Le disque est reconnu par sa description dans `geom disk list` et par son dossier, jamais par son identifiant USB : le stockage est refusé tant que deux consoles sont connectées. La carte SD est en exFAT, que FreeBSD ne lit que par un port, et elle ne donne pas d’étiquette : elle n’est pas proposée.
- Son : l’écoute préalable et les sons des pads passent par `pw-play` quand PipeWire est installé. Les vumètres, l’enregistrement du son de la console et le déplacement des applications entre canaux demandent ce que PipeWire ne dit qu’avec ALSA, sous Linux : les pages disent que cela « n’est pas disponible sur ce système ». Le greffon OSS de PipeWire n’a pas été essayé.
- Dossiers, corbeille, notifications et portails suivent les conventions freedesktop, par D-Bus là où le bureau l’offre.

### OpenBSD, NetBSD et DragonFly

Ils compilent, et la fenêtre s’ouvre avec la console simulée (`openstentor --demo`). La console elle-même n’est pas proposée ; l’application dit « Ce système ne peut pas encore joindre la console. » Elle n’a pas été commencée, parce qu’une supposition fausse écrit sur une vraie console :

- OpenBSD et NetBSD (`sys/dev/usb/uhid.c`, `sys/dev/hid/uhid.c`) attachent un nœud `uhid` pour chaque numéro de rapport d’une interface. La console en utilise quatre (1 à 4) : un transport ouvrirait quatre nœuds et écrirait sans le numéro du rapport, que le nœud ajoute lui-même. Rien de cela n’a été essayé, et sans `ioctl` rien ne dit quel nœud est quelle console.
- DragonFly garde l’ancien `uhid(4)` de FreeBSD, qui n’a pas été lu ici.

## Où est le code

`crates/device/src/platform`, `app/src/platform` et `crates/computer/src/system` contiennent un fichier par
système avec les mêmes éléments dans chacun. Un nouveau système est un nouveau fichier à cet endroit ; le reste du code ne demande jamais
sur quel système il tourne. Ce qui manque à un système est une erreur dont l’interface affiche le texte.
