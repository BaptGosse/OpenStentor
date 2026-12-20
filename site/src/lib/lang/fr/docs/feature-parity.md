# Parité fonctionnelle avec les outils officiels RØDECaster

Cette page liste ce que la RØDECaster Pro II (et sa petite sœur, la RØDECaster Duo) sait faire, par son propre
écran tactile et par le logiciel de bureau de RØDE, et la part qu’OpenStentor couvre aujourd’hui. Elle est écrite d’après
les guides d’utilisation publics de RØDE, ses articles d’aide et les notes de version de son micrologiciel (sources et détails chiffrés dans
[reference-values.md](reference-values.md)). Elle ne reproduit pas les textes de RØDE.

Lecture des colonnes :

- **Où, officiellement** : `console` (écran tactile et boutons seulement), `app` (l’application de bureau officielle seulement), `both`.
- **Depuis le micrologiciel** : premier micrologiciel qui propose la fonction, quand RØDE le documente ; `1.0.0` signifie « dès le lancement » ;
  un tiret signifie que les sources ne le disent pas.
- **OpenStentor aujourd’hui** : `yes`, `yes (sim)`, `partial`, `no`, `out of scope` ou `n/a`, d’après le code et le cahier de tests.
  `yes` signifie vu en fonctionnement sur une vraie console. `yes (sim)` signifie écrit
  et utilisable avec la console simulée intégrée, mais pas encore confirmé sur une vraie. Les tests sont écrits mais n’ont pas encore été lancés,
  donc `(sim)` ne veut pas dire testé. `partial` indique dans les Notes ce qui manque. Considérez cette colonne comme un instantané : le code
  change vite.
- Ce que seul l’outil officiel peut faire par nature est marqué **hors périmètre**, avec un renvoi vers l’outil officiel.

Dénomination : RØDE appelle désormais son application de bureau la « RØDECaster App » (introduite avec l’application 2.0.94, en mai 2025). Les anciens guides
et certaines pages disent encore « RØDE Central », qui est aujourd’hui le nom de l’application multiproduit distincte de RØDE.

## 1. Entrées et microphones

| Fonction | Où, officiellement | Depuis le micrologiciel | OpenStentor aujourd’hui | Notes |
|---|---|---|---|---|
| Quatre entrées combo XLR/TRS (micro, ligne, instrument) | both | 1.0.0 | yes (sim) | La liste des entrées et l’état de chacune sont lus ; voir les lignes suivantes pour ce qui peut être écrit. |
| Gain du microphone en dB (pas + et -) | both | 1.0.0 | yes (sim) | La plage du préampli va de 0 à 76 dB. |
| Alimentation fantôme (48 V) activée ou non | both | 1.0.0 | yes (sim) | |
| Type de microphone (« mic locker » : niveau et rendu propres à chaque microphone) | both | 1.0.0 | yes (sim) | Les onze types que propose la console peuvent être choisis. |
| Modes d’entrée universel dynamique / à condensateur, ligne (Line-in), instrument | both | 1.0.0 | yes (sim) | Le gain et l’état du traitement sont mémorisés par type d’entrée depuis 1.2.0. |
| Inversion de phase (polarité) | console | - | yes (sim) | Non documenté dans le guide public. |
| Liaison stéréo d’entrées voisines (1-2, 2-3, 3-4) | both | 1.0.0 | yes (sim) | La paire liée est panoramiquée à fond à gauche et à droite, avec deux vumètres par fader. |
| Couleur de la voie | both | 1.0.0 | yes (sim) | |
| Noms de voies personnalisés | console | - | partial | Vous pouvez nommer une voie depuis le titre de la page Voies ; le nom reste sur cet ordinateur, pour chaque console et chaque voie, et n’est jamais écrit sur la console. Il s’affiche tant que la voie joue la source pour laquelle il a été donné ; le vider rend le nom de la source. |
| Voie Bluetooth (un appareil à la fois) | both | 1.0.0 | yes (sim) | Gain et réglage de niveau actifs depuis 1.1.2. |
| Voies USB 1 Main, USB 1 Chat, USB 2 | both | 1.0.0 | yes (sim) | La source peut être choisie et son niveau réglé. |
| Voies sans fil : récepteurs RØDE Series IV intégrés (deux sur la Pro II, un sur la Duo) | both | 1.2.0 | partial | Une voie sans fil peut être attribuée à un fader. Réglages, Micros sans fil, et la page Voies montrent l’émetteur de chaque récepteur : connecté ou non, batterie, coupure du son et enregistrement, dans la mesure où la console les envoie. Rien n’a encore été lu sur un vrai émetteur : le sens de ces valeurs est la meilleure lecture de leurs noms (voir [values.md](protocol/values.md), section 2.4). Le nom d’un émetteur n’est pas envoyé : seulement son modèle, qui est une lecture probable. |
| Appairer ou dissocier un émetteur sans fil, état (connexion, enregistrement, coupure, batterie) | both | 1.2.0 | partial | L’état est lu, jamais écrit. L’appairage et la dissociation se font sur la console. Les numéros de série restent masqués tant qu’on ne les demande pas, et ne sont jamais écrits dans un journal ni dans un export. Les valeurs de signal sont affichées telles quelles en mode avancé : leur échelle est inconnue. |
| Commande d’un émetteur Wireless PRO depuis la console | console | 1.3.2 | no | |
| Récepteur Wireless GO II / GO (Gen 3) / ME / PRO sur USB 2 comme voie stéréo supplémentaire | both | 1.5.0 | no | |
| Récepteur Wireless MICRO CAMERA sur USB 2 | both | 1.6.5 | no | |
| Microphones USB RØDE hébergés sur USB 2 (PodMic USB, NT-USB+, NT-USB Mini, VideoMic NTG, VideoMic GO II, XCM-50, XDM-100) | both | 1.3.2 | no | Le traitement propre à la console ne leur est pas appliqué ; le traitement propre au microphone se commande depuis l’écran de la voie. Les microphones USB d’autres marques ne sont pas pris en charge par RØDE. |
| Voies CallMe (invités à distance) comme entrées du mélangeur | both | 1.6.3 | partial | Les voies d’appel peuvent être attribuées à un fader et leur niveau réglé. Voir la section 9. |
| Entrées de périphériques virtuels (Game, Music, A, B) | both | 1.3.4 / 1.4.4 | yes (sim) | Sous Linux, la page Computer y déplace les applications. |
| Entrée casque TRRS 3,5 mm (Duo seulement) | console | Duo launch | yes (sim) | Partage le mixage Headphones 1. |

## 2. Traitement des voies

| Fonction | Où, officiellement | Depuis le micrologiciel | OpenStentor aujourd’hui | Notes |
|---|---|---|---|---|
| Traitement activé ou non par voie (toute voie sauf les pads SMART) | both | 1.0.0 | yes (sim) | Corrigé en 1.3.3 : le traitement restait activé après un redémarrage alors qu’il avait été désactivé. |
| Éditeur simple (Depth, Sparkle, Punch) | both | 1.0.0 | yes (sim) | L’échelle affichée est supposée, à confirmer sur le matériel. |
| Éditeur avancé, une page par processeur APHEX, visualiseur en direct | both | 1.0.0 | yes (sim) | Les courbes sont tracées pour l’égaliseur, le filtre, la porte, le de-esser et le compresseur. La réduction de gain n’est pas affichée : la console n’envoie aucune valeur pour elle (voir la ligne sur la mesure Broadcast). |
| Filtre passe-haut | both | 1.0.0 | yes (sim) | Certains indicateurs d’extension de plage ont un sens inconnu. |
| Noise gate (seuil, attaque, maintien, relâchement, plage, hystérésis) | both | 1.0.0 | yes (sim) | Les unités d’affichage sont encore en cours d’étalonnage. Libellés corrigés en 1.0.6. |
| Dé-esseur | both | 1.0.0 | yes (sim) | |
| Compresseur | both | 1.0.0 | yes (sim) | Gestion du ratio corrigée en 1.6.3 et 1.7.0. Courbe d’affichage du ratio non confirmée. |
| Égaliseur paramétrique à trois bandes (plateau grave, cloche médium, cloche aiguë, gain, Q) | both | 1.0.0 | yes (sim) | |
| Aural Exciter | both | 1.0.0 | yes (sim) | Problème de bruit corrigé en 1.5.2. |
| Big Bottom | both | 1.0.0 | yes (sim) | |
| Panoramique | both | 1.0.0 | yes (sim) | Les voies liées en stéréo sont panoramiquées à fond. |
| Préréglages de traitement : Neutral, Podcast Studio, Broadcast | both | 1.0.0 | yes (sim) | Le choix du préréglage est écrit ; les préréglages ne sont pas effacés à la création d’un show avant 1.0.8. |
| Enregistrer et supprimer des préréglages de traitement personnels | console | 1.0.0 | partial | Vos préréglages sont enregistrés sur l’ordinateur, pas sur la console. |
| Effets de voie toujours actifs : réverbération et écho | console | 1.0.0 | yes (sim) | La réverbération et l’écho se trouvent à l’étape Effects de la page Channels. |
| Indicateur de réduction de gain affiché en mode de mesure Broadcast | console | 1.0.0 | no | Rien à tracer : l’état de la console ne contient que des vumètres de niveau et de crête, et aucun document du protocole ne nomme une valeur pour ce que le compresseur, la porte ou le de-esser retirent. Non affichée plutôt qu’inventée. Le cahier de tests (E05-40) la demande à une console. |
| Réglages fins des effets de voix | console | 1.0.9 | yes (sim) | L’étape Effects de la page Channels les propose. |

## 3. Faders et mixages

| Fonction | Où, officiellement | Depuis le micrologiciel | OpenStentor aujourd’hui | Notes |
|---|---|---|---|---|
| Six faders physiques et trois faders virtuels (Pro II) ; quatre plus trois (Duo) | both | 1.0.0 | yes | Les positions, les couleurs et les coupures en direct sont affichées. |
| Affecter n’importe quelle entrée à n’importe quel fader ; disposition par glisser-déposer | both | 1.0.0 | partial | La source d’une voie se choisit sur la page Voies. « Organiser les voies » (la touche en haut de cette page) montre les faders dans l’ordre avec les sources qui sont sur aucun : faites glisser une source ou un fader sur un fader pour la mettre là ou changer de place, déposez un fader sur la liste pour le libérer, ou choisissez-en un puis choisissez où il va, au clavier aussi. Rien n’est écrit pendant l’organisation : les changements sont listés (« Fader 3 : Music au lieu de Game »), une source qui serait entendue dès son arrivée est annoncée avant l’application (un fader levé, un fader dont la console ne dit pas la place, une voie en écoute, une source avec son propre niveau dans un mixage), puis les étapes sont écrites une à une, dans un ordre qui ne demande jamais une source sur deux faders, en s’arrêtant si une source change sur la console entre-temps, et le résultat est comparé à l’état complet de la console avant d’être annoncé. Seule la source bouge : la page dit que le gate, l’EQ, le compresseur, le de-esser, le préréglage, le panoramique et la sourdine restent avec le fader. Un seul annuler, avec la même question, ramène l’ancien agencement, et après un arrêt en cours de route il peut être remis dans le brouillon. Les agencements peuvent être gardés sous un nom pour chaque console, et « comme sur une console neuve » est proposé pour la Pro II et la Duo (guides). Écrit ; pas encore essayé sur le simulateur ni sur une vraie console. |
| Réglage du niveau des faders depuis l’ordinateur | app | - | yes | Vu sur les faders virtuels. Le niveau d’un fader physique ne peut être écrit qu’après l’avoir activé dans les réglages. |
| Coupure (mute) par voie | both | 1.0.0 | yes | Depuis la page Console, la page Mixes et la ligne de commande. |
| Écoute (solo) par voie, en mode post-fader ou pré-fader | both | 1.0.0 | yes | Le solo ne s’entend que sur Headphones 1. |
| Canal de retour en appuyant ensemble sur Listen et Mute | console | 1.0.0 | no | |
| Vumètres : Default ou Broadcast (dBFS plus réduction de gain) | console | 1.0.0 | partial | Le style peut être choisi dans Réglages ; la réduction de gain n’est pas affichée, la console n’en envoie aucune valeur. |
| Repères de gain unitaire, indication « fader à zéro » | console | 1.0.5 | yes (sim) | Sur les faders dessinés dans Mixages et Ordinateur et sur la page Console : le long repère est à 0 dB et un second lui fait face ; les deux s’épaississent quand le bouton du fader est sur 0 dB, et le repère le plus bas devient long et rouge quand le fader est tout en bas. Rien n’est écrit. |
| Encodeur : un appui fait défiler les sorties de monitoring et les voies virtuelles, un appui long coupe la voie virtuelle sélectionnée | console | 1.0.5 / 1.0.6 | no | Action matérielle seulement. |
| Sous-mixage personnalisé par sortie : niveau par voie, lien avec le mixage principal avec décalage, coupure | both | 1.0.8 | yes (sim) | Le niveau, le lien avec le mixage principal et la coupure se règlent dans la matrice de la page Mixes. |
| Mix-minus par sortie (activé par défaut pour USB Chat, USB 2 et CallMe) | both | 1.0.0 | yes (sim) | Chaque sortie peut exclure sa propre source. |
| Option Main Mix par sortie (par défaut pour les casques depuis 1.1.2) | both | 1.1.2 | yes (sim) | |
| Routage personnalisé pour USB 1 Main, USB 1 Chat, USB 2 et Bluetooth | both | 1.0.5 | yes (sim) | |
| Ducking (réglage de la profondeur, s’applique aussi aux voies de sons) | console | 1.3.2 / 1.3.3 | yes (sim) | La profondeur du ducker peut être réglée sur la page Mixes. |
| Coupure d’urgence | console | - | partial | Lecture seule. |

## 4. Sorties et monitoring

| Fonction | Où, officiellement | Depuis le micrologiciel | OpenStentor aujourd’hui | Notes |
|---|---|---|---|---|
| Quatre sorties casque (Pro II), deux (Duo), boutons de niveau matériels indépendants | console | 1.0.0 | partial | Niveaux lus. |
| Type de casque : haute ou basse sensibilité | both | 1.0.0 | yes (sim) | Optimise la structure de gain. |
| Mode de mixage du casque (Main Mix par défaut ; personnalisé) | both | 1.1.2 | yes (sim) | |
| Sortie de monitoring (enceintes) stéréo symétrique avec niveau réglé à l’encodeur | console | 1.0.0 | partial | Le niveau suit l’encodeur de la console ; la coupure, la coupure automatique et le niveau fixe peuvent être réglés. |
| Coupure automatique du monitoring quand un fader de micro est monté | both | 1.0.0 | yes (sim) | La coupure automatique n’est déclenchée que par les faders de microphones depuis 1.0.4. |
| Coupure automatique de la sortie Bluetooth | both | 1.0.4 | yes (sim) | |
| Niveau fixe (niveau ligne) de la sortie de monitoring | both | 1.0.0 | yes (sim) | |
| Réglage du niveau de sortie du monitoring et du Bluetooth sur l’écran de lecture des enregistrements | console | 1.0.5 | no | |
| Master Compellor (compresseur sur les sorties du Main Mix) | both | 1.0.0 | yes (sim) | Appliqué aux fichiers d’enregistrement du mixage principal depuis 1.3.2. |
| Retard de sortie, de 0 à 2 s, par pas de 1 ms (boutons de 100 ms) | both | 1.0.0 | partial | Le retard du mixage principal va à la milliseconde ou par touches de 100 ms, de 0 à 2 s. La console ne garde qu’un seul retard (`masterDelayOn`, `masterDelaySeconds`) et aucune propriété d’une autre sortie n’est connue : il n’y a donc pas de retard par sortie à proposer. |
| Bascule USB 1 Main stéréo ou multipiste | both | 1.0.5 | yes (sim) | La console se déconnecte un instant quand ce réglage change ; OpenStentor demande d’abord. |
| Mode d’entrée USB 1 étendu (périphérique virtuel) | both | 1.3.4 | partial | Fonction du pilote Windows et macOS. Sous Linux, l’interrupteur « Proposer chaque voie aux autres logiciels » (page Ordinateur, en bas de Canaux virtuels) crée un micro virtuel pour le mixage principal et pour chaque fader qui porte une source, nommé comme dans l’application, avec une touche qui copie le nom. Écrit, pas encore essayé ; voir [platforms.md](platforms.md#channels-offered-to-other-software). |
| Mode d’écoute (pré/post-fader) | both | 1.0.0 | yes (sim) | |

## 5. Pads SMART (tous types)

| Fonction | Où, officiellement | Depuis le micrologiciel | OpenStentor aujourd’hui | Notes |
|---|---|---|---|---|
| 8 pads par banque, 8 banques (64 actions) sur la Pro II ; 6 pads, 48 actions sur la Duo | both | 1.0.0 | yes | Changement de banque et liste des pads. |
| Noms et couleurs des pads | both | 1.0.0 | yes (sim) | |
| Vider un pad, changer le type d’un pad | both | 1.0.0 | yes (sim) | |
| Options du pad effacées au changement de banque (comportement) | console | 1.0.5 | n/a | |
| Pad de son : affecter un fichier WAV ou MP3 | both | 1.0.0 | yes | Par le mode de transfert ; conversion en WAV stéréo 48 kHz 24 bits avec ffmpeg. |
| Pad de son : exporter l’audio vers l’ordinateur | app | 1.0.0 | yes (sim) | Enregistré en entier ou coupé à ses limites. |
| Lecture d’un pad de son : Toggle / One Shot / Hold | both | 1.0.0 | yes (sim) | |
| Pad de son : Loop (pas en One Shot) | both | 1.0.0 | yes (sim) | |
| Pad de son : Replay ou Continue (en Toggle) | both | 1.0.2 | yes (sim) | |
| Pad de son : début et fin de rognage, fondu d’entrée et de sortie, curseur de lecture | both | 1.0.0 | yes (sim) | Page à part. |
| Pad de son : réglage de niveau (trim) par pad | both | 1.3.2 | yes (sim) | Trim conservé après un redémarrage depuis 1.4.4. |
| Pad de son : enregistrer directement dans un pad depuis le mélangeur | console | 1.0.0 | yes | L’ordinateur enregistre, depuis le mixage principal, une voie ou le son de l’ordinateur lui-même, puis le met sur le pad. Linux d’abord. |
| Pad de son : routage du canal de retour, CallMe compris | both | 1.6.4 | no | |
| Pad d’effets : choisir une voie de microphone (une par pad depuis 1.1.1) | both | 1.1.1 | yes (sim) | Quatre microphones et deux voies sans fil peuvent être choisis. |
| Pad d’effets : à verrouillage (latching) ou momentané | both | 1.0.0 | yes (sim) | |
| Pad d’effets : réverbération (coupe-bas, coupe-haut, taille/type) | both | 1.0.0 | partial | La quantité, la coupe-bas et la coupe-haut peuvent être réglées. La taille se choisit parmi les cinq de la console, nommées 1 à 5 parce que leurs noms ne sont pas connus ; elle est derrière En test. |
| Pad d’effets : écho (niveau, coupe-bas, coupe-haut, retard jusqu’à 1 s, déclin) | both | 1.0.0 | yes (sim) | |
| Pad d’effets : mégaphone (intensité) | both | 1.0.0 | yes (sim) | |
| Pad d’effets : robot (trois types de voix, niveau), déguisement de voix, changement de hauteur (grossier et fin, plus ou moins 12 demi-tons) | both | 1.0.0 (more control 1.0.9) | partial | Le robot, le déguisement de voix et le changement de hauteur peuvent être réglés. Les trois types de robot se choisissent derrière En test, nommés 1 à 3 parce que leurs noms ne sont pas connus. Le niveau du robot est affiché et l’éditeur de pad ne le change jamais, car son sens n’est que supposé ; copier, déplacer ou échanger un pad, un nouveau pad d’effets, un import de grille et une restauration emportent sa valeur, et un import de grille refuse une valeur hors de la plage de sa propriété. |
| Pad de mixage : Censor (bip par défaut ou son enregistré personnalisé, à verrouillage ou momentané, réglage de niveau depuis 1.6.9) | both | 1.0.0 | partial | Le niveau et le mode du bip peuvent être réglés ; le son personnel se choisit sur la console. |
| Pad de mixage : Trash Talk (coupe l’envoi vers les voies USB et Bluetooth en mix-minus) | both | 1.0.0 | yes (sim) | |
| Pad de mixage : Fade In/Out (durées de fondu, option Exclude Host) | both | 1.0.0 | yes (sim) | |
| Pad de mixage : Back Channel (choix des sources participantes) | both | 1.0.0 | yes (sim) | Les sources qui vous entendent pendant que le pad est maintenu peuvent être cochées. |
| Pad de mixage : Ducking | both | 1.0.0 | yes (sim) | |
| Pad de déclenchement : message MIDI (CC ou Note, numéro, canal, valeur, on / off / les deux) | both | 1.0.0 | yes (sim) | Le mappage MIDI commence au canal 1 depuis 1.0.8. |
| Pad de déclenchement : jouer un son sur l’ordinateur | none | - | partial | L’éditeur d’un pad à déclencheur a « Sur cet ordinateur » : un son de la bibliothèque, la sortie (la sortie habituelle ou une voie de la console, Linux), le volume (Linux et macOS), toggle, one shot ou hold, et tout arrêter. Ce n’est pas une fonction officielle. Pas encore entendu sur une vraie console. |
| Pad de déclenchement : raccourci clavier | none | - | partial | Le raccourci s’enregistre en le pressant. Il est pressé par le portail RemoteDesktop du bureau (GNOME, KDE), qui demande une seule fois, ou par le système lui-même sous Windows, macOS (autorisation d’accessibilité) et les bureaux X11 sans portail ; Wayland sans le portail ne peut pas le presser, et la page le dit. Écrit, pas encore essayé sous Windows et macOS. Ce n’est pas une fonction officielle. |
| Pad de déclenchement : lancer une commande ou une action d’OpenStentor | none | - | yes (sim) | Réglé depuis le pad ; la liaison est celle de Réglages, Liaisons MIDI. Ne marche que tant qu’OpenStentor tourne. |
| Pad Quick Dial (CallMe, avec indication de l’état de l’appel depuis 1.7.0) | both | 1.6.5 | partial | L’entrée du répertoire et l’emplacement d’appel peuvent être réglés. |
| Pad vidéo (Input 1-4, Scene A-E, Media A-E, Overlay A-E, Auto, Cut, FTB) en mode Sync | console | 1.7.3 | yes (sim) | L’action et son entrée ou sa lettre peuvent être choisies. |
| Progression de la lecture d’un pad affichée à l’écran | console | - | yes (sim) | Une barre court au pied du pad pendant que son son joue, sur la page Pads et sur la page Console, à partir de `padProgress`. Rien n’est écrit. On ne sait pas si une vraie console envoie cette valeur pendant la lecture d’un son : le cahier de tests (E07-116) le vérifie. |
| Copier, déplacer, importer et exporter une banque entière | none | - | yes (sim) | L’importation reste désactivée tant que vous ne l’activez pas dans Settings. |

## 6. Enregistrement et stockage

| Fonction | Où, officiellement | Depuis le micrologiciel | OpenStentor aujourd’hui | Notes |
|---|---|---|---|---|
| Enregistrer sur microSD (SDHC/SDXC) et sur un disque USB-C, simultanément | console | 1.0.0 | partial | Les volumes, l’espace libre et la destination sont lus. |
| Santé de la carte et éjection sûre de la carte SD | app | - | partial | Une ligne d’état (place libre, système de fichiers, erreurs que l’ordinateur peut lire sans rien écrire) et « Éjecter la carte » quand la console la prête. Écrit, pas essayé sur une vraie console. |
| Formater / effacer une carte ou un disque | console, app | 1.0.0 | no | Laissé de côté volontairement tant que chaque écriture n’est pas comprise. |
| Démarrer, arrêter, mettre en pause avec le bouton REC ; deux modes du bouton (pause sur un appui court, ou arrêt sur un appui court) | console | 1.0.0 | yes (sim) | Démarrer, mettre en pause, reprendre et arrêter depuis les pages Console et Recordings. |
| Durée minimale d’enregistrement : 3 s | console | - | n/a | |
| Poser un marqueur pendant l’enregistrement (toucher le minuteur ; la pause en pose aussi un depuis 1.0.2, dans les enregistrements faits en pause depuis 1.6.3) | console | 1.0.2 | yes (sim) | Des marqueurs peuvent être posés pendant l’enregistrement. |
| Multipiste sur microSD / USB : désactivé, pré-fader ou post-fader | both | 1.0.0 | yes (sim) | |
| Contourner le traitement dans les fichiers multipistes | console | 1.0.0 | yes (sim) | Le fichier du mixage principal reste traité. |
| Le contenu multipiste suit la disposition des voies du mélangeur (CallMe et Wireless compris) | console | 1.7.3 | no | Les voies CallMe ne sont pas dans le multipiste USB. |
| Liste des enregistrements et lecture sur l’appareil, sauts de 15 s et de 30 s, sauts de marqueur | console | 1.0.0 | partial | Sur la console : la liste, la lecture et l’arrêt. Sur les copies : lecture depuis n’importe quel endroit, sauts de 15 et de 30 secondes, de 1x à 2x, marqueurs. |
| Rognage et fondus non destructifs sur l’appareil | console | 1.0.0 | partial | Fait sur les copies de l’ordinateur, qui ne sont jamais modifiées : les coupes sont appliquées à l’export. |
| Supprimer des enregistrements (sur la console ou depuis l’application) | both | 1.0.0 | yes | Une copie sur l’ordinateur va à la corbeille. Supprimer sur la console demande d’abord confirmation, en nommant les enregistrements et en disant que c’est irréversible (confirmé sur une console, 18 déc. 2026). |
| Télécharger les enregistrements de la carte SD | app | 1.0.0 | yes (sim) | Chaque fichier est vérifié après sa copie. |
| Exporter avec des préréglages de plateforme ou un format, une fréquence d’échantillonnage, un débit et une sonie personnalisés ; rognage ; export par lot | app | - | partial | WAV, FLAC, MP3, AAC ou Opus, au volume voulu pour les podcasts ou les sites de vidéo, avec coupes, pochette et chapitres ; en mode avancé, la fréquence d’échantillonnage peut être 44,1 ou 48 kHz (telle qu’enregistrée par défaut ; l’Opus est toujours en 48 kHz et le MP3 jamais au-dessus de 48 kHz). |
| Multipiste USB vers une station de travail audio : 16 voies | both | 1.0.0 | partial | Sous Linux, PipeWire présente l’appareil comme une seule entrée de 20 voies (16 dans l’ancienne disposition) dont les ports s’appellent `AUX0` et ainsi de suite ; un logiciel d’enregistrement y lit alors « Line 3 ». OpenStentor peut proposer chaque voie comme un micro à part, à son nom (voir le mode étendu plus haut). Écrit, pas encore essayé. |
| Le bouton REC envoie MIDI CC 17 (canal 1) pour démarrer une station de travail audio | console | 1.0.0 | no | |
| Envoyer les enregistrements vers RØDECaster Studio | both | 1.8.0 beta | out of scope | Service en ligne de RØDE ; hors périmètre. |

## 7. Shows (instantanés de configuration)

| Fonction | Où, officiellement | Depuis le micrologiciel | OpenStentor aujourd’hui | Notes |
|---|---|---|---|---|
| Exporter toute la configuration sous forme de show vers une microSD ou un disque USB | console | 1.0.0 | yes | OpenStentor enregistre plutôt sur l’ordinateur, en masquant les identifiants. |
| Importer un show | console | 1.0.0 | partial | OpenStentor restaure les shows qu’il a enregistrés lui-même ; la restauration reste désactivée tant que vous ne l’activez pas. |
| Nouveau show avec l’assistant de configuration ; conserve la coupure et le solo (1.0.2) | console | 1.0.0 | n/a | Fait sur la console : OpenStentor ne crée, n’efface ni ne réinitialise jamais un show là-bas. Le guide de configuration le dit, et propose d’enregistrer la console telle qu’elle est maintenant. |
| Assistant de configuration (langue, heure, micrologiciel, casques, disposition du mélangeur) | console | 1.0.0 | partial | Un guide de configuration d’OpenStentor, en six étapes qu’on peut passer : langue et thème de l’application, la console avec son modèle et son micrologiciel, les microphones avec le 48 V et l’assistant de gain, les modèles de casques, l’agencement des faders, puis ce qui a été réglé et une proposition d’enregistrer un show. Il s’ouvre tout seul une fois, au premier démarrage avec une console que cet ordinateur n’a jamais vue, et depuis Réglages et À propos. Il n’écrit que par les commandes des autres pages, avec leurs questions et leur annulation. La langue et l’heure de la console ne sont pas réglées par lui. Pas encore vu sur une vraie console. |
| Compatibilité avec les shows exportés depuis un ancien micrologiciel | console | 1.0.7, 1.6.4 | n/a | À gérer lors de la restauration d’anciens shows. |
| Comparer, renommer, dupliquer des shows | none | - | yes (sim) | Fait sur les shows enregistrés sur cet ordinateur. |

## 8. Soundboard et transfert de fichiers

| Fonction | Où, officiellement | Depuis le micrologiciel | OpenStentor aujourd’hui | Notes |
|---|---|---|---|---|
| Mode de transfert (la console expose son stockage ; audio en pause) | app | 1.0.1 | yes | Toujours sorti du mode de transfert après usage. |
| Glisser-déposer des fichiers de sons sur les pads | app | 1.0.0 | yes (sim) | Boîte de dialogue de fichiers (zenity ou kdialog) ou champ de chemin. |
| Seuls les WAV et MP3 sont acceptés ; les fichiers corrompus sont retirés | both | 1.0.1 | yes (sim) | OpenStentor convertit dans le format WAV natif de la console. |
| 4 Go de stockage interne pour les sons des pads | both | 1.0.0 | partial | L’espace est vérifié avant l’envoi ; les fichiers inutilisés peuvent être listés et supprimés. |
| Table de sons sur le PC déclenchée par les pads | none | - | yes (sim) | La page Pads a un second côté, « Sur cet ordinateur » : des touches dans des pages que vous nommez, chacune avec un nom, une couleur, un son de la bibliothèque, un volume et bascule, une fois ou maintenu. Une touche joue depuis un clic, un pad déclencheur MIDI de la console, un raccourci clavier global, la ligne de commande (`openstentor sound play NAME`) ou l’API locale. Les sons jouent sur l’ordinateur, par la sortie habituelle ou une voie de la console, et rien n’est écrit sur la console. Une touche peut être copiée sur un pad, et un pad dont le son est dans la bibliothèque peut devenir une touche. |

## 9. Bluetooth, réseau et appels

| Fonction | Où, officiellement | Depuis le micrologiciel | OpenStentor aujourd’hui | Notes |
|---|---|---|---|---|
| Appairage Bluetooth (Settings, System, Bluetooth) avec voix en bande large ; un appareil à la fois | console | 1.0.0 | partial | État lu : connecté ou non, combien d’appareils sont appairés, visible ou non, avec ce qu’il faut faire quand rien n’est connecté. L’adresse du téléphone n’est jamais affichée et l’appairage se fait sur la console. |
| Prise en charge d’un casque Bluetooth en sortie, coupure automatique, gestion du bruit ambiant | console | 1.0.2 / 1.0.4 / 1.0.6 | no | |
| Wi-Fi (2,4 et 5 GHz) et Ethernet, avec connexions simultanées | console | 1.6.3 | partial | Réglages, Réseau et Bluetooth, dit ce qui est connecté (Ethernet, Wi-Fi), avec ce qu’il faut faire quand rien ne l’est, et un mot de passe Wi-Fi refusé est nommé. Les noms et les adresses restent masqués tant qu’on ne les demande pas ; les mots de passe ne sont jamais lus, affichés ni écrits dans un journal. La force du signal n’est pas envoyée par la console. WEP pris en charge depuis 1.0.4 ; réseaux WPA3 non listés (1.6.6). |
| Date et heure, synchronisation NTP, fuseau horaire, affichage sur l’écran d’accueil | console | 1.0.7 | partial | Le fuseau horaire, l’heure d’été, le format de l’heure et l’horloge de l’écran d’accueil sont affichés. La date, l’heure et le réglage NTP ne sont pas dans l’état de la console : l’application le dit au lieu d’afficher une valeur. Le format de l’heure et l’horloge de l’écran d’accueil ne sont écrits que derrière Réglages, En test. Le fuseau horaire est lu, jamais écrit : une seule zone est nommée et une écriture ne déplace pas l’horloge. |
| Langue (10 langues d’interface) | both | 1.0.0 | yes (sim) | Règle la langue de l’écran de la console. |
| RØDE CallMe : appels de RØDECaster à RØDECaster par code | console | 1.6.3 (final 1.6.5) | partial | Non reproduit : il faut enregistrer l’appareil sur le portail de RØDE. L’alternative est l’onglet Invités de la page Diffusion, qui envoie n’importe quelle application d’appel (Discord, Zoom, Jitsi, un téléphone en Bluetooth) sur la voie Chat et lui fait écouter USB 1 chat, un mix-minus. Écrit, pas encore essayé. Voir [guests.md](guests.md). |
| Invités CallMe par navigateur web (URL et code QR) | console | 1.6.3 | partial | L’alternative est « Inviter un invité » : une salle VDO.Ninja au nom tiré au hasard, un lien à copier pour l’invité et le lien de l’hôte ouvert dans le navigateur, puis le navigateur de l’hôte envoyé sur Chat et USB 1 chat. Aussi `openstentor guest invite`. Pas de QR code. Écrit, pas encore essayé. Voir [guests.md](guests.md). |
| CallMe : activer l’hébergement, accepter ou refuser, file d’attente de deux appelants au plus | console | 1.6.3 | partial | L’interrupteur d’hébergement et l’état de chaque emplacement d’appel (libre, connexion, en appel, bientôt terminé) sont affichés en mots simples, jamais modifiés. L’autre côté d’un appel n’est jamais lu. |
| Emplacements CallMe Quick Dial, confirmation de suppression (1.6.8) | console | 1.6.3 | no | |
| CallMe Pro : SIP (UDP, TCP, TLS, réponse automatique), codecs (Opus, G.722, G.711, PCM), tampon de gigue, jusqu’à trois voies | console | 1.6.3 | partial | Le fait qu’un compte soit rempli et que la console soit enregistrée est affiché ; le nom du compte reste masqué tant qu’on ne le demande pas et les mots de passe ne sont jamais lus. Pas modifié. Les paiements sont hors périmètre. |
| CallMe : sortie en streaming Icecast (« CALLME ICECAST ») | console | 1.7.4 beta | partial | Écrit, pas encore essayé. OpenStentor diffuse lui-même le mixage principal de la console vers des serveurs Icecast, SHOUTcast et AzuraCast, depuis cet ordinateur, au lieu de passer par le cloud de RØDE : voir [streaming.md](streaming.md). |
| Chiffrement de bout en bout de l’audio CallMe | console | 1.6.3 | n/a | |
| Usage de Tailscale ou d’un autre réseau privé | none | - | n/a | Pas une fonction officielle. |

## 10. MIDI

| Fonction | Où, officiellement | Depuis le micrologiciel | OpenStentor aujourd’hui | Notes |
|---|---|---|---|---|
| Périphérique USB MIDI (« RØDECaster Pro MIDI » sur USB 1), à activer dans les réglages système | both | 1.0.0 | yes (sim) | |
| Messages par défaut des pads : CC sur le canal 1, numérotés selon la position | console | 1.0.0 | partial | Les pads de déclenchement sont modifiables. |
| Messages de contrôle reçus par la console : REC (CC 17), banque de pads (CC 0), bouton de voie (CC 20), écoute (CC 24), coupure (CC 27), pad (CC 35), couleur du pad (CC 37) | console | - | no | D’après les articles d’aide de RØDE ; à vérifier avant de s’y fier. |
| Corrections des messages en double et des Note On/Off | console | 1.0.6, 1.0.8 | n/a | |
| Modèles de mappage MIDI pour une station de travail audio et le Stream Deck | none | - | no | RØDE ne publie que des articles pratiques. |

## 11. RØDECaster Sync et Video

| Fonction | Où, officiellement | Depuis le micrologiciel | OpenStentor aujourd’hui | Notes |
|---|---|---|---|---|
| Mode Sync : un seul câble USB-C vers une RØDECaster Video CORE ; mélangeur partagé à neuf voies | console | 1.7.3 | partial | L’état de Sync et les voies vidéo sont affichés ; Sync s’active sur la console. |
| Compatibilité étendue avec RØDECaster Video et Video S (demande leur micrologiciel 1.4) | console | 1.7.6 | no | |
| Correction de la coupure automatique avec le sans-fil et Sync | console | 1.7.7 | n/a | |
| Pads vidéo (voir section 5), REC lance l’enregistrement vidéo | console | 1.7.3 | partial | Les pads vidéo peuvent être réglés, voir la section 5. |
| Scene Builder, ISO, éléments de bascule et d’audio de scène | app | app 2.0.65 | out of scope | Hors périmètre : produit vidéo. |
| Commander deux appareils RØDECaster depuis une seule application | app | 1.3.4 | yes (sim) | Plusieurs consoles peuvent être connectées en même temps. |

## 12. Streamer X

| Fonction | Où, officiellement | Depuis le micrologiciel | OpenStentor aujourd’hui | Notes |
|---|---|---|---|---|
| Faders de mixage du stream et de mixage de monitoring par voie | app | - | partial | Les préréglages du mixage du stream sont affichés et peuvent être choisis. |
| Profils : Streaming, Presentation, Video Call, Gaming, Custom (enregistrés dans l’application) | app | app 2.0.62 | partial | Le préréglage du mixage du stream peut être choisi. Vos propres profils d’un mixage sont gardés sur cet ordinateur : ce que joue une sortie est enregistré sous un nom et rappelé sur n’importe quelle sortie, après une question qui dit ce qui changerait ; les profils d’usine ne sont pas reproduits. |
| Traitement APHEX par voie, alimentation fantôme, mode instrument, appairage sans fil | app | - | partial | Le traitement, l’alimentation fantôme et les modes d’entrée se règlent dans la page Voies (voir les sections 1 et 2). L’appairage d’un émetteur sans fil se fait sur la console (voir la section 1). |
| Mode présentation pour les pads | app | - | partial | Écrit, pas encore essayé : la touche « Présentation » de la page Pads (ou Ctrl+Maj+P) montre les pads de la banque seuls, aussi grands que la fenêtre le permet, pour un écran tactile ou un second écran ; Échap ou « Quitter » revient, avec une touche plein écran. |
| Micrologiciel du Streamer X | app | - | out of scope | Utilisez la RØDECaster App officielle. |

## 13. Casques et écran de monitoring (console seulement)

| Fonction | Où, officiellement | Depuis le micrologiciel | OpenStentor aujourd’hui | Notes |
|---|---|---|---|---|
| Icône du show sur l’écran d’accueil, accès aux enregistrements, icône de stockage | console | 1.0.0 | n/a | |
| Anneau de LED indiquant le volume du casque sur la Duo | console | 1.3.3 | n/a | |
| Niveaux des casques de la RØDECaster Duo enregistrés au démarrage | console | 1.5.0 | n/a | |
| Écoute préalable des pads de son à partir de la banque 2 (Duo) | console | 1.5.0 | n/a | |

## 14. Réglages système

| Fonction | Où, officiellement | Depuis le micrologiciel | OpenStentor aujourd’hui | Notes |
|---|---|---|---|---|
| Luminosité de l’écran | both | 1.4.4 persistent | yes (sim) | |
| Luminosité des LED des boutons | both | - | yes (sim) | |
| Minuterie de mise en veille de l’écran | console | - | yes (sim) | Une liste fixe de durées est proposée. |
| Thème | console | - | partial | Le numéro du thème est affiché en mode avancé. On ne sait pas à quoi ressemble chaque numéro, donc il n’est pas modifié. |
| Style des vumètres (Default ou Broadcast) | both | 1.0.0 | yes (sim) | |
| Comportement du bouton REC | console | 1.0.0 | yes (sim) | |
| Informations sur l’appareil (numéro de série, micrologiciel, stockage) | both | 1.0.0 | partial | Le micrologiciel, le stockage et les détails de la version sont affichés ; le numéro de série est masqué. |
| Retour aux réglages d’usine (« Erase and Reset Device ») | both | 1.0.0 | out of scope | La version de l’application réinstalle le micrologiciel (sert aussi à quitter la bêta). Hors périmètre pour OpenStentor : beaucoup d’écritures et destructif. |
| Alimentation : USB-C PD 30 W (15 V, 2 A) ; avertissement de faible puissance | console | 1.0.0 | n/a | |
| Arrêt par double appui sur le bouton d’alimentation | console | 1.0.6 | n/a | |
| Fréquence d’échantillonnage, tampon, latence, nombre de voies USB | none | - | yes (sim) | Diagnostic en lecture seule. |
| Nom de la console | both | - | partial | La console n’envoie que son modèle (« RODECaster Pro II »), pas un nom qu’une personne lui aurait donné : Réglages l’affiche donc comme le modèle. |

## 15. Micrologiciel

| Fonction | Où, officiellement | Depuis le micrologiciel | OpenStentor aujourd’hui | Notes |
|---|---|---|---|---|
| Mise à jour du micrologiciel depuis la console (Wi-Fi ou Ethernet) | console | 1.0.0 | out of scope | Utilisez la console ou la RØDECaster App officielle. |
| Mise à jour du micrologiciel par l’application de bureau en USB | app | 1.0.0 | out of scope | OpenStentor renvoie vers l’outil officiel. |
| Canal bêta (toucher la zone d’infos dans Device Information une douzaine de fois) | console | - | out of scope | |
| Retour à la version stable par un retour aux réglages d’usine dans l’application | app | - | out of scope | |
| Comparaison de la version installée avec la dernière version publiée, avec un lien | none | - | partial | OpenStentor affiche l’état du micrologiciel et ouvre l’adresse de la mise à jour. |
| Les mises à jour facultatives du micrologiciel peuvent être désactivées (RØDE Central) | app | app 2.0.110 | out of scope | |

## 16. Raccourcis et automatisation

| Fonction | Où, officiellement | Depuis le micrologiciel | OpenStentor aujourd’hui | Notes |
|---|---|---|---|---|
| Commande du Stream Deck par MIDI | none (help article) | - | partial | Un Stream Deck peut lancer des commandes d’OpenStentor ; il ne passe pas par MIDI. |
| Plugin Stream Deck pour la console (le plugin de RØDE) | app | - | partial | Le module Bitfocus Companion d’OpenStentor pilote les coupures, les faders virtuels, les pads, les banques et l’enregistreur, avec un retour en direct et des barres de niveau. Ne sont pas couverts : tout ce que l’API n’expose pas (OBS, diffusion, shows). Le plugin de RØDE n’a pas été examiné, et rien n’a été essayé sur une vraie console. |
| Raccourcis clavier et scripts déclenchés par les pads | none | - | partial | Les pads lancent des commandes, des sons et des raccourcis par des liaisons MIDI, réglées depuis la page Pads ou depuis Réglages. Les raccourcis globaux fonctionnent là où le bureau les propose (GNOME 48 et suivants, KDE). |
| Ligne de commande : `save-show`, `info` | none | - | yes (sim) | Pas une fonction officielle. |
| Zone de notification, lancement à l’ouverture de session, notifications de déconnexion | none | - | yes (sim) | Chaque notification a son interrupteur. GNOME n’affiche aucune icône de zone de notification sans son extension. |
| OBS Studio : scènes changées par une banque de pads, mode studio avec un pad Take, coupure ou fondu, et tally sur les pads | none | - | partial | Depuis la 0.7.0, par le serveur WebSocket intégré à OBS 28 et suivants : rien n’est installé dans OBS. OBS, Scènes et pads : chaque pad d’une banque reçoit une scène, un pad Take envoie l’aperçu à l’antenne, la transition est une coupure ou un fondu, et le pad de la scène à l’antenne s’allume dans la page et, si vous le demandez, sur la console. Écrit ; pas encore essayé avec OBS et une vraie console. |
| OBS Studio : afficher ou masquer une source, couper le son d’une entrée, tampon de replay, capture d’écran, caméra virtuelle, enregistrement et diffusion depuis un pad ; un fader virtuel qui règle le volume d’une entrée | none | - | partial | Chacune est une action de pad sous « Commander OBS » dans l’éditeur d’un pad. En mode avancé, un fader virtuel peut être lié à une entrée d’OBS, et un fader physique n’est jamais déplacé. Écrit ; pas encore essayé avec OBS et une vraie console. |
| Commande à distance depuis un téléphone ou une tablette : faders, coupures, pads, enregistreur | none | - | partial | Une page servie par OpenStentor sur le même réseau, pour Android et iOS sans rien installer. C’est désactivé tant que vous ne l’activez pas, un code à 6 chiffres appaire chaque appareil, et le trafic est en HTTP simple : utilisez un réseau de confiance. Réglages, Contrôle à distance liste les appareils appairés et les oublie. Écrit ; pas encore essayé avec une vraie console. |
| Annuler et rétablir les réglages de la console changés depuis OpenStentor | none | - | partial | Les Réglages ont des touches Annuler et Rétablir à côté du champ de recherche, avec Ctrl+Z, Ctrl+Maj+Z et Ctrl+Y. Le glissement d’un curseur est une seule étape. L’historique s’arrête avec la console, et les réglages d’OpenStentor lui-même n’en font pas partie. Écrit ; pas encore essayé avec une vraie console. |
| Partager le mixage sur le réseau local : un flux HTTP (navigateur, VLC, OBS), un flux RTP à faible latence annoncé par SAP, l’interphone VBAN dans les deux sens | none | - | partial | Pas dans les outils officiels. Désactivé tant qu’on ne l’active pas, réseau local seulement, rien n’est écrit sur la console. Diffusion, Réseau local. Écrit sans console et sans être compilé : voir [local-network.md](local-network.md) pour ce qui n’est pas vérifié. |
| Sorties son sur le réseau : un serveur RTSP (VLC, ffplay, Media Source d’OBS ; UDP et TCP, mot de passe et liste d’adresses) et le son NDI par GStreamer quand son extension NDI et le runtime NDI sont installés | none | - | partial | Pas dans les outils officiels. Avancé, désactivé par défaut. La bibliothèque de NDI n’est jamais fournie, et NDI® est une marque déposée de Vizrt NDI AB. Écrit sans console et sans compilateur : voir [local-network.md](local-network.md). |
| Mixages faits sur cet ordinateur à partir des voies de la console, pour envoyer ce dont chaque sortie a besoin et laisser des voies de côté | none | - | partial | Rien n’est écrit dans la console : les mixages n’existent que sur cet ordinateur. Chaque voie a un interrupteur et un niveau, et en mode avancé une coupure et un panoramique ; le mixage est mono ou stéréo, avec un limiteur à -1 dBFS. Les sorties réseau, l’interphone et la diffusion radio peuvent l’envoyer, et sous Linux il peut être proposé aux autres logiciels. Écrit sans console et sans compilateur : voir [local-network.md](local-network.md). |
| Canaux virtuels : un micro fait de plusieurs voies de la console, avec coupure basse, réduction de bruit et d’autres effets, pour Discord, OBS ou un appel | none | - | partial | Un onglet de la page Ordinateur, entre Lecture et Micros ; c’est aussi un mixage de Diffusion, Mixages, donc la radio et les sorties réseau peuvent l’envoyer. Huit effets dans l’ordre de votre choix, et une réduction de bruit (RNNoise) identique sur tous les systèmes, qui ajoute 20 ms. Sous Linux, c’est un micro à part entière ; sous Windows et macOS, il est joué dans un câble virtuel que vous installez. Rien n’est écrit dans la console. Écrit, effets testés sur des sons fabriqués, pas essayé dans un vrai appel, ni sous Windows ni sous macOS : voir [virtual-channels.md](virtual-channels.md). |
| macOS et Windows | app | - | partial | Les deux s’installent et s’ouvrent sur des machines d’essai ; aucune n’a encore servi avec une console. |

## Volontairement non reproduit

RØDECaster Studio (envoi en ligne, connexion au compte), la gestion des abonnements CallMe et les paiements, la création d’un compte RØDE,
et le côté vidéo de la RØDECaster Video sont hors périmètre : ils dépendent des services en ligne de RØDE ou d’un autre produit.
