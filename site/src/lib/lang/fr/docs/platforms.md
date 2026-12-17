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
| Linux, Mageia 10 | x86-64 et ARM64 | `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu` | le rpm de Fedora, essayé dans un conteneur Mageia 10, sans console |
| Snap | x86-64 et ARM64 | `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu` | recette snapcraft construite sur GitHub, installée et lancée sur la machine, sans console |
| Windows 10 et 11 | x86-64 | `x86_64-pc-windows-msvc` | sur Windows Server 2025 |
| Windows 11 | ARM64 | `aarch64-pc-windows-msvc` | compilation croisée sur Windows Server 2025 |
| Windows 10 | x86 32 bits | `i686-pc-windows-msvc` | compilation croisée sur Windows Server 2025 |
| macOS 12 et suivants | Apple silicon et Intel | les deux dans une seule application | sur macOS 15 |
| FreeBSD, NetBSD | x86-64 | `x86_64-unknown-freebsd`, `x86_64-unknown-netbsd` | vérifié par le compilateur seulement, pas de paquet |
| Linux | POWER, IBM Z (big-endian) | `powerpc64le-`, `s390x-unknown-linux-gnu` | vérifié par le compilateur seulement, pas de paquet |

Aucun code ne dépend de SSE, de NEON ni de l’ordre des octets en mémoire. Les processeurs 32 bits ont besoin des
instructions atomiques 64 bits, que possèdent ARMv7 et tous les x86 depuis le Pentium ; ARMv6 (Raspberry Pi 1 et Zero) n’est
pas pris en charge.

## Ce qui marche où

« Écrit » signifie que le code existe et compile, et qu’il n’a jamais été essayé avec une console.

| | Linux | Windows | macOS | BSD |
|-|-------|---------|-------|-----|
| Console : faders, pads, réglages, shows | fonctionne | écrit | écrit | pas d’accès à la console ; la démo fonctionne |
| Branchement et débranchement | signalés par le système | cherchés chaque seconde | cherchés chaque seconde | non |
| Protection contre le blocage | garde ou noyau, vérifié avant l’ouverture | voir [plus bas](#freeze-protection) | voir plus bas | sans objet |
| Plusieurs consoles | oui | oui, stockage refusé tant que deux sont connectées | comme Windows | non |
| Stockage des pads et carte SD | udisks | écrit | écrit | non |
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

## Stockage de la console

La console prête son stockage de pads et sa carte SD comme des disques USB. OpenStentor les reconnaît à leur
identité et à leurs dossiers, et ne touche jamais à un autre disque.

- Linux : `lsblk` et `udisksctl`.
- Windows : le disque est trouvé par WMI. Il est ensuite verrouillé et démonté avec les commandes de volume
  documentées, qui échouent quand un programme a encore un fichier ouvert. OpenStentor n’utilise pas « Éjecter » : le
  stockage fait partie du même périphérique USB que l’interface de contrôle et la carte son, et Windows
  les couperait tous. Cela passe par Windows PowerShell ; un ordinateur dont la stratégie interdit
  `Add-Type` (mode de langage contraint, Windows en mode S) ne peut pas faire de transferts.
- macOS : `diskutil`, et `system_profiler` pour l’identité USB de chaque disque. Quand il ne dit rien, la carte
  SD n’est reconnue que par son nom et son dossier.

La console ne reprend jamais son stockage tant que cet ordinateur s’en sert : OpenStentor le démonte d’abord,
y compris quand une exécution précédente ou le système l’a monté, et demande quand il n’y arrive pas. macOS monte la carte SD en
écriture ; OpenStentor la remonte en lecture seule avant de la lire. Windows ne le peut pas : la carte y reste
accessible en écriture aux autres programmes pendant une copie, et OpenStentor ne fait que la lire.

Avec deux consoles connectées, Windows et macOS refusent tout stockage tant qu’il n’y a pas été essayé : voir
[architecture/consoles.md](architecture/consoles.md#what-each-system-provides).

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

## Où est le code

`crates/device/src/platform`, `app/src/platform` et `crates/computer/src/system` contiennent un fichier par
système avec les mêmes éléments dans chacun. Un nouveau système est un nouveau fichier à cet endroit ; le reste du code ne demande jamais
sur quel système il tourne. Ce qui manque à un système est une erreur dont l’interface affiche le texte.
