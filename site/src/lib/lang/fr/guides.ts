import { COMPATIBLE, NAME } from '#lib/brand.ts';
import type { GuidesBundle, Library, Words } from '../types.ts';

const PARAMETER = 'usbhid.quirks=0x19f7:0x0094:0x00000400,0x19f7:0x0037:0x00000400,0x19f7:0x0092:0x00000400,0x19f7:0x0078:0x00000400';

export const WORDS: Words = {
	guides: 'Guides',
	guidesIntro: `Des réponses courtes aux questions qu’on se pose en branchant une ${COMPATIBLE} à un ordinateur, surtout sous Linux. Elles servent même sans ${NAME}.`,
	home: 'Accueil',
	onThisPage: 'Sur cette page',
	questions: 'Questions fréquentes',
	related: 'À lire ensuite',
	checkedOn: 'Dernière vérification : {date}.',
	independence: `${NAME} est un projet indépendant. Il n’est ni affilié à RØDE Microphones, ni approuvé ou pris en charge par cette société. RØDE et RØDECaster sont des marques de leur propriétaire, citées ici seulement pour dire avec quoi le logiciel fonctionne.`,
	more: 'Le reste',
	moreText: 'Pour installer OpenStentor, l’automatiser ou savoir ce qui marche déjà :',
	status: `${NAME} est en développement. Ses fonctions sont vérifiées peu à peu sur une vraie ${COMPATIBLE}, et chaque page dit ce qui reste à essayer.`,
	back: 'Tous les guides'
};

export const LIBRARY: Library = {
	linux: {
		slug: 'rodecaster-pro-2-linux',
		title: `Utiliser la ${COMPATIBLE} sous Linux`,
		seoTitle: `Utiliser la ${COMPATIBLE} sous Linux`,
		description: `La RODECaster Pro 2 fonctionne sous Linux comme carte son USB, sans pilote. Les modes USB, le multipiste dans PipeWire et le réglage qui évite les blocages.`,
		summary: 'Ce qui marche sans rien installer, les modes USB, le multipiste dans PipeWire, et comment éviter que la console se fige.',
		lead: `Le son et la carte microSD fonctionnent sans rien installer : l’ordinateur voit une carte son USB et un disque exFAT, tous deux ordinaires. En revanche, la RØDECaster App n’existe que pour Windows et macOS, et RØDE indique ne pas prendre Linux officiellement en charge. Ce qui suit a été relevé sur une console en micrologiciel 1.7.7, avec PipeWire.`,
		published: '2026-12-16',
		modified: '2026-12-17',
		sections: [
			{
				id: 'at-a-glance',
				title: 'En résumé',
				blocks: [
					{
						table: {
							head: ['Ce que vous voulez', 'Sous Linux'],
							rows: [
								['Jouer du son vers la console et en enregistrer, par USB', 'Fonctionne, sans pilote'],
								['Enregistrer chaque fader sur sa piste (multipiste)', 'Fonctionne : [voir les voies](#multipiste), puis [les enregistrer dans OBS](guide:obs)'],
								['Faders, mixages, effets, pads et enregistrement sur la carte', 'Fonctionnent sur la console, avec ou sans ordinateur'],
								['Copier les enregistrements sur l’ordinateur', 'Fonctionne : [trois façons](guide:recordings)'],
								['Mettre des sons sur les pads', 'L’application de RØDE le fait sous Windows et macOS. Sous Linux : [comment](guide:pads)'],
								['Envoyer chaque application sur son fader', 'Fonctionne avec PipeWire : [comment](guide:faders)'],
								['Régler la console depuis l’ordinateur', `Pas d’application RØDE pour Linux. ${NAME} en couvre une partie : [la liste](features)`],
								['Éviter que la console se fige', 'Avec la garde des paquets d’OpenStentor ou un réglage du noyau : [voir plus bas](#blocage)']
							]
						}
					}
				]
			},
			{
				id: 'works',
				title: 'Ce qui marche sans logiciel',
				blocks: [
					{
						ul: [
							'**Le son par USB.** Jouez et enregistrez avec PipeWire, PulseAudio ou ALSA, comme avec n’importe quelle interface USB. Le centre d’aide de RØDE explique que ses produits USB sont en général reconnus comme des périphériques audio USB génériques sous Linux, sans les logiciels de RØDE ([RØDE : prise en charge de Linux](https://help.rode.com/hc/en-us/articles/9028082796175-Are-R%C3%98DE-USB-Products-Supported-on-Linux-Computers), en anglais).',
							'**Tout ce qui se fait sur la console.** Les faders, les coupures, les mixages, les effets, les pads SMART et l’enregistrement sur la carte n’ont pas besoin d’ordinateur.',
							'**La carte.** Sortez la carte microSD et lisez-la dans un lecteur, ou demandez à la console de la prêter par USB : voir [copier les enregistrements](guide:recordings).'
						]
					}
				]
			},
			{
				id: 'missing',
				title: 'Ce qui manque',
				blocks: [
					{
						ul: [
							'**La RØDECaster App.** Elle règle la console depuis un ordinateur (réglages, pads, shows, micrologiciel) et n’existe que pour Windows et macOS. RØDE Central, l’application qui l’a précédée, est elle aussi réservée à Windows et macOS.',
							'**Les périphériques virtuels.** Sous Windows et macOS, le pilote de RØDE ajoute Game, Music, A et B comme sorties séparées. Sous Linux, il n’y a pas besoin de pilote, car ces sorties sont de simples voies USB : voir [comment s’en servir](guide:faders).',
							`**Les mises à jour du micrologiciel.** Elles passent par l’application de RØDE. ${NAME} ne met pas le micrologiciel à jour.`
						]
					},
					{ p: `${NAME} est une application libre et gratuite qui permet d’en faire une partie sous Linux. La [liste des fonctions](features) indique ce qui marche, ce qui n’a été essayé qu’avec une console simulée et ce qui se fait encore sur la console.` }
				]
			},
			{
				id: 'usb-modes',
				title: 'Les modes USB',
				blocks: [
					{ p: 'La console change d’identité USB quand vous changez ses réglages USB. L’identifiant du fabricant est toujours `19f7`. Branchez la console sur son port USB 1, puis lisez l’identifiant :' },
					{ code: 'lsusb -d 19f7:' },
					{
						table: {
							head: ['Réglage de la console', 'Identifiant USB', 'Sous Linux'],
							rows: [
								['Multipiste désactivé, entrée USB 1 standard', '`19f7:0037`', 'Mixage stéréo. Pas encore relevé.'],
								['Multipiste activé (pré ou post-fader), entrée USB 1 standard', '`19f7:0092`', 'Capture multipiste. Pas encore relevé.'],
								['Multipiste désactivé, entrée USB 1 étendue', '`19f7:0078`', 'Pas encore relevé.'],
								['Multipiste activé, entrée USB 1 étendue', '`19f7:0094`', 'Relevé sur une vraie console : [les voies](#multipiste).'],
								['Port USB 2', '`19f7:0026`', 'Une seconde carte son. Elle n’accepte aucune commande.'],
								['Mise à jour du micrologiciel', '`19f7:0030`', 'La console se met à jour : n’y touchez pas.']
							]
						}
					},
					{ p: 'Le multipiste s’active dans les réglages de la console, sous Outputs, Multitrack, USB, d’après le guide de RØDE. Quand vous changez de mode, la console disparaît du bus USB pendant quelques secondes, puis revient avec un autre identifiant.' }
				]
			},
			{
				id: 'multipiste',
				title: 'Le multipiste dans PipeWire',
				blocks: [
					{ p: 'Avec le multipiste activé et l’entrée USB 1 étendue (`19f7:0094`), PipeWire liste ces périphériques pour la console, relevés sur une Pro II en micrologiciel 1.7.7 :' },
					{
						table: {
							head: ['Sens', 'Noms', 'Nombre'],
							rows: [
								['Lecture (vers la console)', 'System, Chat, Game, Music, Virtual A, Virtual B', '6 sorties stéréo'],
								['Capture (depuis la console)', 'Main, Fader 1 à 6, Virtual Fader 1 à 3', '10 entrées stéréo'],
								['Appels', '« Chat » pour jouer, « Microphone » pour écouter', 'Une paire stéréo à part']
							]
						}
					},
					{ p: 'Depuis le micrologiciel 1.7.3, les pistes numérotées suivent l’ordre des faders de la console, et le mixage principal reste sur la première paire. Ouvrez `wpctl status`, `pavucontrol` ou `qpwgraph` pour les voir, puis choisissez chacune comme entrée dans OBS, Ardour, Reaper ou Audacity.' },
					{ p: 'Si vous ne voyez qu’un périphérique stéréo « Analogique » ou « Numérique », votre système ne connaît peut-être pas encore la console : mettez-le d’abord à jour. Ouvrez ensuite la liste des profils de la carte (onglet Configuration de `pavucontrol`) et essayez le profil Pro Audio, qui montre chaque voie comme un port distinct. Un utilisateur rapporte qu’il fonctionne avec cette console.' }
				]
			},
			{
				id: 'blocage',
				title: 'Éviter que la console se fige',
				blocks: [
					{ p: `Pendant les essais, jouer du son et lire la carte n’ont jamais figé la console. Le problème vient des programmes qui la règlent depuis l’ordinateur, ${NAME} compris. Dès qu’un de ces programmes a ouvert une session, la console lui signale chaque changement, par exemple un fader bougé, et attend que l’ordinateur le lise. Si le programme se ferme ou plante, plus rien ne lit et la console attend indéfiniment. Les faders et les boutons ne répondent plus, et il faut la redémarrer.` },
					{ p: 'Pour éviter ça, il faut que quelque chose continue à lire. Le noyau Linux peut s’en charger avec un paramètre, `HID_QUIRK_ALWAYS_POLL`. Voici la ligne pour une Pro II, avec les quatre modes USB du tableau ci-dessus :' },
					{ code: PARAMETER },
					{
						ul: [
							'Fedora et les systèmes avec grubby : `sudo grubby --update-kernel=ALL --args="…"` avec le paramètre ci-dessus.',
							'GRUB ailleurs : ajoutez-le à `GRUB_CMDLINE_LINUX` dans `/etc/default/grub`, puis lancez `update-grub` ou `grub2-mkconfig`.',
							'systemd-boot : ajoutez-le à `/etc/kernel/cmdline`, puis réinstallez les entrées du noyau.'
						]
					},
					{ p: 'Redémarrez ensuite l’ordinateur, car le noyau ne lit ce paramètre qu’au démarrage. Il accepte quatre entrées en tout, tous périphériques confondus : ne recopiez pas une liste plus longue. Si vous avez déjà un `usbhid.quirks`, fusionnez les deux, sinon le second remplace le premier.' },
					{ note: `Les paquets rpm, deb et Arch d’${NAME} installent un petit service, la garde, qui fait ce travail sans paramètre du noyau ni redémarrage. Il démarre quand vous branchez la console, lit ce qu’elle envoie et le jette. Il est encore en test. Si ni la garde ni le paramètre ne sont actifs, ${NAME} refuse d’ouvrir la console, et son assistant \`openstentor-protect\` peut régler le paramètre après vous avoir montré ce qu’il va changer.` },
					{ p: 'Si la console est déjà figée, redémarrez-la. La [page d’aide sur la protection contre le blocage](docs:install#freeze-protection) donne plus de détails.' }
				]
			},
			{
				id: 'where',
				title: `Ce que fait ${NAME}`,
				blocks: [
					{ p: `${NAME} affiche la console en direct et permet de la régler depuis l’ordinateur : le traitement des voix, les faders, les mixages, les pads, les enregistrements et les shows. Il est gratuit, sous licence MPL 2.0, et fait d’abord pour Linux. Les versions Windows et macOS n’ont pas encore été essayées avec une console. Vous pouvez [le télécharger](downloads) ou lire [la liste de ses fonctions](features).` }
				]
			}
		],
		questions: [
			[`Existe-t-il une application officielle de RØDE pour la ${COMPATIBLE} sous Linux ?`, 'Non. La RØDECaster App existe pour Windows et macOS, et RØDE indique que ses logiciels ne sont pas officiellement pris en charge sous Linux. La console elle-même est vue comme un périphérique audio USB.'],
			['La RODECaster Pro 2 fonctionne-t-elle avec PipeWire ?', 'Oui pour le son. Sur une console en micrologiciel 1.7.7, en mode multipiste et entrée étendue, PipeWire liste six sorties stéréo et dix entrées stéréo. Les autres modes n’ont pas encore été relevés.'],
			['Ma RODECaster Pro 2 n’apparaît pas sous Linux. Que vérifier ?', 'Branchez un câble de données sur le port USB 1, puis lancez `lsusb -d 19f7:` pour savoir si le système la voit. Regardez ensuite `wpctl status`, mettez à jour PipeWire et les profils audio, et essayez le profil Pro Audio de la carte. Le port USB 2 est une seconde carte son, à part. Le guide sur [la console absente ou muette](guide:detect) reprend chaque étape.'],
			['Pourquoi les faders de ma console se figent-ils ?', 'Un programme réglait la console, puis a cessé de lire ce qu’elle envoie, et elle attend toujours qu’on la lise. Redémarrez-la pour la débloquer. La garde des paquets d’OpenStentor ou le paramètre du noyau donné sur cette page évitent que ça se reproduise.'],
			['Puis-je enregistrer chaque fader sur sa piste sous Linux ?', 'Oui. Avec le multipiste activé, chaque fader est une entrée à part dans PipeWire, et OBS, Ardour, Reaper ou Audacity devraient pouvoir les enregistrer séparément. [Le guide d’OBS](guide:obs) donne la liste des entrées et ce qui n’a pas encore été essayé.'],
			['Je viens de brancher la console. Par où commencer ?', 'Branchez-la au port USB 1 et ouvrez OpenStentor. Au tout premier démarrage, quand une console répond, le guide de configuration s’ouvre tout seul. Il a six étapes et vous pouvez passer chacune : langue et thème, la console et son micrologiciel, les microphones, les casques, l’agencement des faders et ce qui a été réglé. Vous pouvez le rouvrir depuis Réglages et À propos. Rien n’est créé, effacé ni réinitialisé sur la console. Cette fonction n’a pas encore été essayée sur une vraie console.']
		]
	},

	pads: {
		slug: 'rodecaster-sons-des-pads-depuis-ordinateur',
		title: 'Charger des sons sur les pads de la RØDECaster',
		seoTitle: 'Charger des sons sur les pads de la RØDECaster',
		description: 'Charger des fichiers WAV ou MP3 sur les pads d’une RODECaster Pro 2 depuis un ordinateur, y compris sous Linux où l’application de RØDE ne tourne pas.',
		summary: 'Les fichiers que les pads acceptent et les façons de les charger, y compris sous Linux.',
		lead: `Les pads de la ${COMPATIBLE} jouent des fichiers WAV ou MP3. Sous Windows et macOS, on les charge en les glissant dans l’application de RØDE. Sous Linux, ${NAME} peut le faire. On peut aussi enregistrer un son dans un pad directement sur la console, sans ordinateur.`,
		published: '2026-12-16',
		modified: '2026-12-17',
		sections: [
			{
				id: 'accepts',
				title: 'Ce que la console accepte',
				blocks: [
					{
						ul: [
							'Les fichiers WAV ou MP3, d’après le guide de RØDE. La console supprime les fichiers qu’elle ne sait pas lire.',
							'Huit pads par banque et huit banques : 64 sons, rangés dans 4 Go de stockage interne.',
							'Charger un son sur un pad remplace celui qui s’y trouvait.'
						]
					},
					{ p: `La console joue du WAV stéréo en 48 kHz et 24 bits. ${NAME} convertit les autres fichiers tout seul. Pour le faire vous-même avec ffmpeg :` },
					{ code: 'ffmpeg -i mon-son.ogg -ar 48000 -ac 2 -c:a pcm_s24le mon-son.wav' }
				]
			},
			{
				id: 'ways',
				title: 'Les façons de charger un pad',
				blocks: [
					{
						ul: [
							'**Sur la console.** Enregistrez une source de la table de mixage dans un pad, sans ordinateur. Voir le [guide des pads SMART](https://rode.com/en/user-guides/rodecaster-pro-ii/using-the-smart-pads) de RØDE, en anglais.',
							'**Avec l’application de RØDE,** sous Windows ou macOS : reliez la console au port USB 1 et glissez un fichier sur le pad.',
							`**Avec ${NAME},** sous Linux : choisissez le fichier dans la page Pads.`
						]
					},
					{ p: 'En mode de transfert, la console prête le stockage des pads comme un disque USB, et un gestionnaire de fichiers pourrait donc y copier des sons. Mieux vaut l’éviter, car RØDE ne publie pas la façon dont ce stockage est organisé.' }
				]
			},
			{
				id: 'linux',
				title: `Sous Linux avec ${NAME}`,
				blocks: [
					{
						ol: [
							'Reliez la console à son port USB 1 et ouvrez l’application.',
							'Ouvrez la page Pads et choisissez un pad, ou un emplacement vide.',
							'Appuyez sur « Ajouter un son » et choisissez votre fichier.'
						]
					},
					{ p: 'L’application s’occupe du reste. Elle met la console en mode de transfert, attend que son stockage apparaisse comme un disque USB (elle le monte avec `udisksctl` si votre bureau ne l’a pas fait), copie le fichier dans le dossier du pad, démonte le disque et sort la console du mode de transfert.' },
					{ p: 'Elle a besoin de `ffmpeg` pour la conversion, de `udisks2` pour le montage et de `zenity` ou `kdialog` pour la fenêtre de choix du fichier. Les paquets RPM et deb les installent. Sans outil de fenêtre, la page affiche un champ pour saisir le chemin.' },
					{ note: 'Pendant le transfert, la console n’a plus de son et ses commandes ne répondent pas, donc ne le faites pas à l’antenne. Elle sort du mode de transfert à la fin, même en cas d’erreur, d’annulation ou si vous fermez l’application. Si jamais elle y reste, débranchez le câble USB et rebranchez-le.' },
					{ p: `L’envoi d’un son sur un pad a été essayé sur une vraie ${COMPATIBLE}, et il marche. D’autres réglages des pads n’ont encore été essayés qu’avec la console simulée : voir la [liste des fonctions](features) et les [résultats des tests](tests).` }
				]
			}
		],
		questions: [
			['Quels fichiers puis-je mettre sur les pads ?', 'Du WAV et du MP3. Les autres formats doivent être convertis avant, ce que l’application fait avec ffmpeg.'],
			['Combien de sons la RODECaster Pro 2 peut-elle contenir ?', 'Soixante-quatre, un par pad : huit pads dans chacune des huit banques. Le stockage interne est de 4 Go.'],
			['Puis-je charger les pads sans l’application de RØDE ?', 'Oui. Vous pouvez enregistrer dans le pad sur la console, ou passer par une application qui gère son mode de transfert, comme OpenStentor sous Linux.'],
			['Pourquoi le son s’arrête-t-il pendant que je charge un pad ?', 'Pour prêter son stockage à l’ordinateur, la console passe en mode de transfert, et elle coupe alors son audio et ses commandes. Tout revient à la fin du transfert.'],
			['Un pad peut-il jouer un son qui se trouve sur l’ordinateur ?', 'Oui, avec OpenStentor. Dans l’éditeur d’un pad à déclencheur, « Sur cet ordinateur » permet de jouer un son, d’envoyer un raccourci clavier ou de lancer une commande. OpenStentor doit être ouvert. Cette fonction n’a pas encore été essayée sur une vraie console.'],
			['Comment jouer un son qui n’est pas sur la console ?', 'Dans OpenStentor, la page Pads a un second côté, « Sur cet ordinateur ». Il contient des touches, et chacune joue un son de votre bibliothèque. Vous en mettez autant que vous voulez. Une touche joue depuis un clic, un pad déclencheur MIDI de la console, un raccourci clavier ou la ligne de commande. Le son sort sur la sortie habituelle ou sur une voie de la console, pour arriver dans le stream. Rien n’est écrit sur la console. Cette fonction n’a pas encore été essayée sur une vraie console.']
		]
	},

	recordings: {
		slug: 'rodecaster-enregistrements-vers-ordinateur',
		title: 'Copier les enregistrements de la RØDECaster',
		seoTitle: 'Copier les enregistrements de la RØDECaster',
		description: 'Trois façons de copier les enregistrements d’une RODECaster Pro 2 sur un ordinateur Linux : la carte dans un lecteur, le mode USB, ou OpenStentor.',
		summary: 'Avec un lecteur de cartes, par le câble USB, ou avec OpenStentor, qui vérifie chaque fichier copié.',
		lead: `Les enregistrements de la ${COMPATIBLE} sont sur sa carte microSD (ou sur un disque USB), en fichiers WAV de 24 bits et 48 kHz. Pour les copier, vous pouvez mettre la carte dans un lecteur, demander à la console de la prêter par USB, ou passer par ${NAME}, qui vérifie en plus que les copies sont complètes.`,
		published: '2026-12-16',
		modified: '2026-12-19',
		sections: [
			{
				id: 'reader',
				title: 'La carte dans un lecteur',
				blocks: [
					{
						ol: [
							'Arrêtez l’enregistrement, puis éteignez la console ou éjectez la carte depuis son menu.',
							'Sortez la carte microSD et mettez-la dans un lecteur de cartes.',
							'Ouvrez-la dans votre gestionnaire de fichiers et copiez les fichiers. La carte est en exFAT, que Linux lit sans rien ajouter depuis le noyau 5.7. Avec un noyau plus ancien, installez `exfatprogs` ou `exfat-fuse`.',
							'Éjectez la carte depuis le gestionnaire de fichiers avant de la retirer.'
						]
					},
					{ p: 'Les fichiers sont dans un dossier nommé `RODECaster`, avec un sous-dossier par enregistrement, nommé d’après un numéro et la date. C’est ce que décrit le centre d’aide de RØDE ([transférer un podcast vers un ordinateur](https://help.rode.com/hc/en-us/articles/10983661939471), en anglais). Quand l’enregistrement multipiste est activé, chaque enregistrement contient aussi les pistes de ses voies.' }
				]
			},
			{
				id: 'transfer',
				title: 'Le mode de transfert, par USB',
				blocks: [
					{ p: 'Reliez le port USB 1 de la console à l’ordinateur. La console ne prête sa carte que si une application le lui demande. C’est le « mode de transfert », que l’application de RØDE déclenche sous Windows et macOS. La carte apparaît alors sur l’ordinateur comme un disque USB à part, nommé `RodeCaster`, avec le même format exFAT et les mêmes dossiers que ci-dessus.' },
					{ p: 'Pendant ce temps, la console fait comme si la carte était retirée et coupe son audio : ne le faites pas pendant une émission. Si le câble se débranche en cours de route, rebranchez-le et recommencez.' }
				]
			},
			{
				id: 'app',
				title: `Avec ${NAME}`,
				blocks: [
					{
						ol: [
							'Ouvrez la page Enregistrements.',
							'Cochez les enregistrements voulus.',
							'Appuyez sur « Copier sur cet ordinateur » et choisissez le dossier.'
						]
					},
					{
						ul: [
							'L’application demande le mode de transfert à la console, n’ouvre que sa carte et la rend à la fin.',
							'Elle n’écrit rien sur la carte et n’y supprime rien.',
							'Après la copie, elle compare la taille et le SHA-256 de chaque fichier.',
							'Si la copie est interrompue, elle reprend là où elle s’était arrêtée. Les enregistrements déjà copiés sont indiqués dans la liste.',
							'« Écouter sur cet ordinateur » joue la copie d’un enregistrement qui se trouve sur cet ordinateur. S’il n’y en a pas, « Copier et écouter ici » la copie, puis la joue quand la copie est finie. Elle peut aussi exporter les pistes en FLAC ou en MP3 avec ffmpeg.',
							'Quand la console joue elle-même un enregistrement de sa carte, le son va vers les sorties de la console, pas vers cet ordinateur, et la page le dit : un ordinateur silencieux n’est pas une panne.'
						]
					},
					{ note: `La copie par ${NAME} n’a encore été essayée qu’avec la console simulée, et elle reste à confirmer sur une vraie ${COMPATIBLE}. Si la console reste en mode de transfert, débranchez le câble USB et rebranchez-le.` }
				]
			}
		],
		questions: [
			['Où la RODECaster Pro 2 range-t-elle ses enregistrements ?', 'Sur la carte microSD, ou sur un disque USB-C, en fichiers WAV de 24 bits et 48 kHz. La console peut enregistrer sur les deux à la fois.'],
			['Faut-il l’application de RØDE pour copier les enregistrements ?', 'Non, il suffit de sortir la carte et de la mettre dans un lecteur. Par le câble USB, en revanche, il faut une application qui demande le mode de transfert à la console.'],
			['Linux sait-il lire la carte de la console ?', 'Oui. La carte est en exFAT, que les noyaux Linux lisent sans paquet supplémentaire depuis la version 5.7.'],
			['Peut-on retirer la carte quand la console est allumée ?', 'RØDE conseille de l’éjecter depuis le menu de la console, ou d’éteindre la console avant. Ne la retirez jamais pendant un enregistrement.']
		]
	},

	faders: {
		slug: 'rodecaster-une-application-par-fader',
		title: 'Mettre chaque appli sur son fader RØDECaster',
		seoTitle: 'Mettre chaque appli sur son fader RØDECaster',
		description: 'Sous Linux avec PipeWire, envoyez le jeu, la musique et la discussion sur des faders séparés de la RODECaster Pro 2 et réglez le volume de chacun à part.',
		summary: 'Mettre le jeu, la musique et la discussion sur des faders séparés, avec PipeWire et sans pilote.',
		lead: `Pour baisser le jeu sans baisser vos amis, il faut que chaque application arrive sur sa propre voie. Sous Windows et macOS, c’est le pilote de RØDE qui s’en charge. Sous Linux, pas besoin de pilote : les voies de la ${COMPATIBLE} sont déjà là, comme des sorties USB, et PipeWire peut envoyer une application sur celle que vous voulez.`,
		published: '2026-12-16',
		modified: '2026-12-19',
		sections: [
			{
				id: 'setup',
				title: 'Régler la console',
				blocks: [
					{ p: 'Activez le multipiste et choisissez l’entrée USB 1 étendue dans les réglages USB de la console. Elle revient alors sur le bus USB sous l’identifiant `19f7:0094`. C’est le seul mode relevé pour l’instant, les autres sont [listés ici](guide:linux#usb-modes). Pour vérifier :' },
					{ code: 'lsusb -d 19f7:\nwpctl status' },
					{ p: 'Côté lecture, six sorties doivent apparaître : RODECaster Pro II System, Chat, Game, Music, Virtual A et Virtual B. Sur la console, chacune est une voie de la table de mixage, à laquelle il faut donner un fader.' }
				]
			},
			{
				id: 'by-hand',
				title: 'Déplacer une application à la main',
				blocks: [
					{ p: 'Lancez l’application et jouez quelque chose. Puis, au choix :' },
					{
						ul: [
							'ouvrez `pavucontrol`, allez à l’onglet Lecture et choisissez la sortie de chaque application dans sa liste déroulante, ou',
							'dans un terminal, repérez le flux et la sortie, puis déplacez l’un vers l’autre :'
						]
					},
					{ code: 'pactl list short sink-inputs\npactl list short sinks\npactl move-sink-input FLUX SORTIE' },
					{ p: 'Les deux passent par la couche PulseAudio de PipeWire. Le changement dure jusqu’à ce que vous fermiez l’application.' },
					{
						ul: [
							'**Les appels.** Utilisez la paire Chat dans les deux sens : RODECaster Pro II Chat en sortie et RODECaster Pro II Microphone en entrée de l’application d’appel. La console retire l’interlocuteur de ce qu’il entend. Aucun vrai appel n’a encore été essayé sous Linux.',
							'**Une application qui a choisi son propre périphérique** (certaines applications d’appel et de jeu le font) ne peut pas être déplacée de l’extérieur. Il faut changer le périphérique dans ses réglages.',
							'**Les boucles.** N’envoyez pas ce que la console enregistre vers ses propres sorties, sinon vous allez vous entendre.'
						]
					}
				]
			},
			{
				id: 'app',
				title: `Avec ${NAME}`,
				blocks: [
					{ p: 'La page Ordinateur, onglet Lecture, a une bande pour chaque voie de la console, l’une sous l’autre, de la couleur de son fader. Chaque application est une ligne dans la bande où elle joue, avec son nom, « En lecture » et un voyant tant qu’elle fait du son, son volume et sa touche de coupure. Les applications qui jouent viennent en premier. Glissez une ligne vers une autre bande (une bande vide dit « Glissez une application ici »), ou utilisez son menu. Avec « Toujours ici », l’application reviendra sur le même fader la prochaine fois, et sa ligne dit « Joue sur … ». Si une application insiste pour utiliser son propre périphérique, sa ligne le dit et vous indique quel réglage changer.' },
					{ p: 'Quand une application dit au système ce qu’elle joue, sa ligne montre le morceau ou la vidéo à la place de « En lecture ». C’est ainsi que vous reconnaissez une application web, qui porte le nom de son navigateur. Quand une application produit plusieurs sons, comme deux onglets d’un navigateur, choisissez « Une ligne par son » dans son menu : chaque son a alors sa propre voie, son volume et sa touche de coupure.' },
					{ note: 'L’application ne déplace rien tant que vous ne le demandez pas.' }
				]
			}
		],
		questions: [
			['Puis-je mettre Discord, un jeu et Spotify sur des faders séparés sous Linux ?', 'Oui, avec la console en mode multipiste étendu. Chat, Game et Music sont alors des sorties PipeWire comme les autres, et vous envoyez chaque application sur celle de votre choix.'],
			['Faut-il le pilote de périphériques virtuels de RØDE sous Linux ?', 'Non. Ce pilote est pour Windows et macOS. Sous Linux, les voies apparaissent dès que la console est branchée dans le bon mode.'],
			['Pourquoi une application revient-elle sur la sortie principale après un redémarrage ?', 'Parce qu’un déplacement fait avec pavucontrol ou pactl n’est pas gardé. Dans OpenStentor, « Toujours ici » le retient.'],
			['Quelle sortie utiliser pour les appels ?', 'La paire Chat, en sortie et en entrée de l’application d’appel. La console retire l’interlocuteur de son propre retour.'],
			['Puis-je donner à une voie un nom de mon choix ?', 'Sur la console, une voie porte le nom de sa source. Dans OpenStentor, vous pouvez taper un autre nom sur la page Voies. Il s’affiche partout dans l’application, mais il reste sur l’ordinateur et la console ne le connaît pas.'],
			['Comment mettre un microphone sur un autre fader ?', 'Dans OpenStentor, appuyez sur « Organiser les voies » en haut de la page Voies, puis faites glisser la source sur le fader voulu. Vous pouvez aussi appuyer sur une source, puis sur l’endroit où elle va. Rien n’est écrit pendant que vous organisez. Avant d’appliquer quoi que ce soit, la page demande confirmation si une source serait entendue aussitôt, et le précise pour un microphone qui pourrait provoquer un larsen. Cette fonction n’a pas encore été essayée sur une vraie console.']
		]
	},

	virtual: {
		slug: 'nettoyer-vos-micros-pour-discord-ou-obs',
		title: 'Nettoyer vos micros pour Discord ou OBS',
		seoTitle: 'Nettoyer vos micros pour Discord ou OBS',
		description: 'Créez un canal virtuel avec OpenStentor 0.7.0 : vos micros de la RODECaster Pro 2 sans bruit de ventilateur, en un micro pour Discord, OBS ou un appel.',
		summary: 'Un micro fait des voies que vous choisissez, avec coupure basse, réduction de bruit et d’autres effets, que Discord, OBS ou un appel peuvent choisir.',
		lead: `Un canal virtuel est un micro fait de plusieurs voies de la ${COMPATIBLE}. Vous choisissez ce qui entre, ce qui lui arrive et d’où il sort : vos deux micros sans le bruit du ventilateur, avec les pads ajoutés tels quels, pour Discord. Rien n’est écrit dans la console, et les voies elles-mêmes ne changent pas. C’est un onglet de la page Ordinateur, entre Lecture et Micros, dans ${NAME} 0.7.0.`,
		credit: `Écrit par Baptiste Gosselin pour ${NAME} 0.7.0, d’après la documentation et le code du projet. Les effets ont été testés sur des sons fabriqués. Une vraie voix dans un vrai appel, Windows, macOS et les câbles virtuels n’ont pas encore été essayés.`,
		published: '2026-12-19',
		modified: '2026-12-19',
		sections: [
			{
				id: 'make',
				title: '1. En faire un',
				blocks: [
					{
						ol: [
							'Ouvrez Ordinateur, puis l’onglet Canaux virtuels, et appuyez sur « Créer un canal virtuel ».',
							'Choisissez un départ : « Mes micros, sans bruit » (les voies qui portent un micro entrent, la coupure basse et la réduction de bruit sont allumées), « Micros et pads », « Tout » (toutes les voies, sans aucun effet) ou « Vide ».',
							'Changez son « Nom » si vous voulez. C’est le nom que les autres logiciels afficheront.'
						]
					},
					{ p: 'Depuis Voies, la touche « Nettoyer ce micro pour les appels… » sous Voix ouvre le même onglet pour ce micro seul.' }
				]
			},
			{
				id: 'in',
				title: '2. Ce qui entre',
				blocks: [
					{ p: 'Sous « Ce qui entre », les touches sont les voies de la console, avec leur couleur et leur numéro : appuyez sur une touche pour retirer une voie ou la remettre. Un fader sans source n’est pas montré. Chaque voie qui entre a son « Niveau de … », de coupé à +10 dB, et une touche :' },
					{
						ul: [
							'« Effets » : la voie passe par les effets ;',
							'« Tel quel » : elle est ajoutée après eux. C’est la place habituelle des pads, de la musique et des appels, car la réduction de bruit prend pour du bruit tout ce qui n’est pas une voix.'
						]
					},
					{ p: 'Ce qui passe à côté des effets attend aussi longtemps qu’eux, de sorte que les deux restent en phase.' }
				]
			},
			{
				id: 'effects',
				title: '3. Ce qui lui arrive',
				blocks: [
					{ p: 'Sous « Ce qui lui arrive », huit effets, chacun une fois, dans un ordre que vous changez avec « Plus tôt » et « Plus tard ». Le son passe par les touches allumées, de haut en bas, puis par le master du mixage et son limiteur. « Réglages de … » ouvre les réglages d’un effet : quelques-uns en mode simple, tous en mode avancé.' },
					{
						table: {
							head: ['Effet', 'Ce qu’il fait'],
							rows: [
								['Coupure basse', 'Enlève les grondements.'],
								['Réduction de bruit', 'Enlève ce qui n’est pas une voix : le ventilateur, le clavier, la pièce.'],
								['Noise gate', 'Ferme le son tant que personne ne parle.'],
								['De-esser', 'Adoucit les « s » et les « ch ».'],
								['Égaliseur', 'Plus plein, plus clair ou plus brillant.'],
								['Compresseur', 'Rapproche les mots faibles et forts.'],
								['Gain', 'Plus fort ou moins fort.'],
								['Limiteur', 'Jamais au-dessus d’un niveau.']
							]
						}
					},
					{ p: 'Allumer ou éteindre un effet, le déplacer ou changer un réglage se fait en fondu, donc rien ne claque. La lecture à côté d’une touche allumée dit ce que l’effet enlève à l’instant.' },
					{ p: 'La réduction de bruit est [RNNoise](https://gitlab.xiph.org/xiph/rnnoise), identique sous Linux, Windows et macOS, sans rien à installer. Elle retient le son de 20 ms, et la page le dit : les autres effets n’ajoutent rien. À 90 %, la force habituelle, le bruit peut baisser de 20 dB au plus ; à 100 %, une voix peut sonner creux.' }
				]
			},
			{
				id: 'out',
				title: '4. D’où il sort',
				blocks: [
					{ p: 'Sous « Micro pour les autres logiciels », allumez l’interrupteur, et Discord, OBS ou un appel peuvent choisir ce canal comme micro. « Dans l’autre logiciel, choisissez ce micro : » montre son nom, avec « Copier le nom ».' },
					{
						ul: [
							'Dans Discord : Paramètres utilisateur, Voix et vidéo, Périphérique d’entrée, puis le nom affiché.',
							'Dans OBS : ajoutez une capture d’entrée audio et choisissez le même nom.',
							'Quand un logiciel utilise déjà un micro, il est listé sous « D’où il sort », et « Utiliser ici » lui donne ce canal.'
						]
					},
					{ p: 'Pour la radio ou le réseau, choisissez le canal virtuel comme « Mixage » de la radio ou d’une sortie dans Diffusion : un canal virtuel est aussi un mixage de l’onglet Mixages. « Écouter ici » le joue sur cet ordinateur (Linux) : les micros y sont, mettez donc un casque.' }
				]
			},
			{
				id: 'systems',
				title: 'Linux, Windows et macOS',
				blocks: [
					{
						ul: [
							'Sous Linux, le micro est une source appelée « RØDECaster: nom de la voie », créée tant qu’OpenStentor tourne.',
							'Windows et macOS ne laissent qu’un pilote ajouter un micro, et OpenStentor n’en installe aucun. Installez un câble virtuel, [VB-CABLE](https://vb-audio.com/Cable/) sous Windows ou [BlackHole](https://github.com/ExistentialAudio/BlackHole) sous macOS : OpenStentor le trouve, un interrupteur apparaît, et la page dit quel micro choisir dans l’autre logiciel. Un câble porte une seule voie.',
							'Sans câble, les sorties de Diffusion envoient quand même le canal, et OBS peut les lire. L’enregistrement de la console ne change pas.'
						]
					}
				]
			},
			{
				id: 'others',
				title: 'D’autres façons de faire un micro',
				blocks: [
					{ p: 'Au bas de l’onglet, « D’autres façons de faire un micro » en garde deux autres. « Nouvelle source combinée » est faite par PipeWire lui-même : elle marche même quand OpenStentor est fermé, et peut utiliser DeepFilterNet, une réduction de bruit plus forte, mais elle n’a ni niveaux ni autre effet, et n’apparaît qu’après un redémarrage de PipeWire. « Proposer chaque voie aux autres logiciels » donne à chaque voie son propre micro, tel quel.' }
				]
			},
			{
				id: 'checked',
				title: 'Ce qui a été vérifié',
				blocks: [
					{
						ul: [
							'Sur des sons fabriqués : un souffle baisse de plus de 12 dB pendant qu’une voix synthétique garde son niveau à 3 dB près, le retard est celui que dit la page, l’ordre des effets compte, et allumer, déplacer ou régler un effet ne laisse aucune marche dans le son.',
							'Pas encore essayé : une vraie voix dans un vrai appel, Windows, macOS et les câbles virtuels.'
						]
					}
				]
			}
		],
		questions: [
			['Cela change-t-il la console ?', 'Non. Rien n’est écrit dans la console, et les voies elles-mêmes ne changent pas. Le canal virtuel n’existe que sur l’ordinateur, tant qu’OpenStentor tourne.'],
			['Cela marchera-t-il dans Discord et OBS ?', 'Sous Linux, le micro apparaît dans les deux. Sous Windows et macOS, il faut un câble virtuel. Un vrai appel avec lui n’a pas encore été essayé.'],
			['Pourquoi les pads et la musique sont-ils « Tel quel » ?', 'La réduction de bruit prend pour du bruit tout ce qui n’est pas une voix : la musique et les sons seraient coupés. Les touches réglées sur « Tel quel » sont ajoutées après les effets.'],
			['La réduction de bruit ajoute-t-elle un retard ?', 'Oui, 20 ms. La page le dit, et ce qui passe à côté des effets attend aussi longtemps, donc tout reste en phase.']
		]
	},

	detect: {
		slug: 'rodecaster-introuvable-ou-muette-linux',
		title: 'Dépanner une RØDECaster absente ou muette',
		seoTitle: 'Dépanner une RØDECaster absente ou muette',
		description: 'RODECaster Pro 2 non détectée ou sans son sous Linux : les vérifications à faire avec lsusb et wpctl, puis le profil et la sortie audio à choisir.',
		summary: 'Cinq vérifications à faire dans l’ordre, du port USB à la table de mixage.',
		lead: `Soit l’ordinateur ne voit pas la console, soit il la voit mais aucun son n’entre ni ne sort. Commencez par le câble et remontez jusqu’à la table de mixage. Tout ce qui suit vient d’une seule console, une ${COMPATIBLE} au micrologiciel 1.7.7, et d’un relevé de son graphe PipeWire. Ce qui n’a pas été essayé est signalé.`,
		credit: `Écrit par Baptiste Gosselin, vérifié le 16 décembre 2026 sur une ${COMPATIBLE} au micrologiciel 1.7.7. Le graphe PipeWire utilisé ici a été enregistré avec PipeWire 1.6.12. La distribution et le noyau de cette machine n’ont pas été notés.`,
		published: '2026-12-16',
		modified: '2026-12-16',
		sections: [
			{
				id: 'checks',
				title: 'Les vérifications, dans l’ordre',
				blocks: [
					{
						table: {
							head: ['Vérification', 'Comment', 'Si elle échoue'],
							rows: [
								['L’ordinateur voit la console sur le bus USB', '`lsusb -d 19f7:`', '[Le bus USB](#usb)'],
								['Le système audio voit la carte', '`wpctl status`', '[La carte](#card)'],
								['La carte est sur un profil qui montre les voies', 'Réglages du son, ou `pavucontrol`', '[Le profil](#profile)'],
								['L’application joue vers la console', '`wpctl status`, `pavucontrol`', '[La sortie](#output)'],
								['La console laisse passer le son', 'L’écran de la console', '[La console](#console)']
							]
						}
					}
				]
			},
			{
				id: 'usb',
				title: '1. L’ordinateur voit-il la console ?',
				blocks: [
					{ p: 'Branchez la console sur son port USB 1, attendez quelques secondes, puis lancez :' },
					{ code: 'lsusb -d 19f7:' },
					{ p: 'L’identifiant du fabricant est toujours `19f7`. L’identifiant du produit dépend des réglages USB de la console. Les identifiants possibles sont :' },
					{
						table: {
							head: ['Identifiant', 'Ce que c’est'],
							rows: [
								['`19f7:0037`', 'Multipiste coupé, entrée USB 1 standard'],
								['`19f7:0092`', 'Multipiste actif (avant ou après le fader), entrée USB 1 standard'],
								['`19f7:0078`', 'Multipiste coupé, entrée USB 1 étendue'],
								['`19f7:0094`', 'Multipiste actif (avant ou après le fader), entrée USB 1 étendue'],
								['`19f7:0026`', 'Le port USB 2 : une seconde carte son, qui ne prend aucune commande'],
								['`19f7:0030`', 'La console met son micrologiciel à jour : n’y touchez pas']
							]
						}
					},
					{ p: 'Si vous venez de changer les réglages USB, attendez un peu : la console quitte le bus et revient avec un autre identifiant. Avec l’un des quatre premiers identifiants, l’ordinateur voit la console, et le câble et le port ne sont pas en cause. `19f7:0026` veut dire que le câble est dans le port USB 2. Selon RØDE, seul l’USB 1 offre le multipiste et le transfert des données de la carte, et l’USB 2 est une seconde carte son à deux entrées et deux sorties ([RØDE : connexions USB](https://rode.com/en-au/user-guides/rodecaster-pro-ii/a-guide-to-setting-up-usb-connections-on-the-rodecaster-pro-ii), en anglais).' },
					{ p: 'Si `lsusb` n’affiche rien, l’ordinateur ne voit pas la console et le système audio n’y peut rien. Essayez un autre câble, un autre port ou un autre ordinateur. Les câbles défectueux et les concentrateurs USB n’ont pas été essayés.' }
				]
			},
			{
				id: 'card',
				title: '2. Le système audio voit-il la carte ?',
				blocks: [
					{ code: 'wpctl status' },
					{ p: 'Sur la console qui a servi au relevé, la carte s’appelle « RODECaster Pro II », utilise le pilote `snd_usb_audio` et porte dans ses composants l’identifiant de son mode USB (`USB19f7:0094`).' },
					{ p: 'Si `lsusb` affiche la console mais que `wpctl status` n’affiche pas la carte, la cause n’est pas connue pour l’instant. Seul PipeWire 1.6.12 a été essayé, sur une seule machine : ni PulseAudio seul, ni un PipeWire plus ancien, ni une autre distribution. Si vous demandez de l’aide, donnez ce qu’affichent `lsusb -d 19f7:` et `wpctl status`.' }
				]
			},
			{
				id: 'profile',
				title: '3. La carte est-elle sur un profil qui montre les voies ?',
				blocks: [
					{ p: 'La carte a trois profils :' },
					{
						ul: [
							'`off` : la carte existe et rien ne joue ni n’enregistre.',
							'`HiFi`, nommé « RODECaster Pro II » : PipeWire liste 6 sorties et 11 entrées pour la console, nommées d’après ses voies. Les noms viennent du fichier de cas d’usage de la carte, dans la configuration ALSA du système.',
							'`pro-audio`, nommé « Pro Audio » : 2 sorties et 2 entrées. Leurs ports n’ont pas été relevés.'
						]
					},
					{ p: 'Choisissez le profil dans les réglages du son de votre bureau, ou dans l’onglet Configuration de `pavucontrol`. Dans un terminal, `pactl set-card-profile` fait la même chose : le nom de la carte ressemble à `alsa_card.usb-R__DE_RODECaster_Pro_II_SERIAL-00`, où SERIAL est le numéro de série de votre console. Cette commande n’a pas été essayée sur une carte laissée sur `off`.' },
					{ p: 'Si vous ne voyez qu’un périphérique stéréo « Analogique » ou « Numérique », votre système ne connaît peut-être pas encore le profil de la console. Mettez-le d’abord à jour. Ce cas n’a pas été rencontré pendant les essais.' }
				]
			},
			{
				id: 'output',
				title: '4. L’application joue-t-elle vers la console ?',
				blocks: [
					{ p: 'Dans le profil `HiFi` et le mode multipiste avec l’entrée étendue (`19f7:0094`), ces sorties existent dans PipeWire :' },
					{
						table: {
							head: ['Sortie', 'Comment RØDE l’appelle'],
							rows: [
								['`RODECaster Pro II System`', 'La voie USB 1 ([RØDE : périphériques virtuels](https://rode.com/en-hr/user-guides/rodecaster-pro-ii/virtual-devices), en anglais : « System »)'],
								['`RODECaster Pro II Chat`', 'La voie USB 1 Chat'],
								['`RODECaster Pro II Game, Music, Virtual A, Virtual B`', 'Les périphériques virtuels Game, Music, A et B, qu’une voie peut prendre pour entrée']
							]
						}
					},
					{ p: 'Si la sortie par défaut de votre système est la carte son de l’ordinateur ou un casque, rien n’arrive à la console. Choisissez « RODECaster Pro II System » comme sortie, dans les réglages du son ou dans l’onglet Périphériques de sortie de `pavucontrol`, ou dans un terminal :' },
					{ code: 'wpctl status\nwpctl set-default ID' },
					{ p: 'où ID est le numéro que `wpctl status` affiche devant la sortie. Les noms du tableau viennent du relevé, mais personne n’a encore joué de son vers chacune des six sorties.' }
				]
			},
			{
				id: 'console',
				title: '5. La console laisse-t-elle passer le son ?',
				blocks: [
					{ p: 'Le son qui quitte l’ordinateur arrive sur une voie de la table de mixage de la console. Selon RØDE, une Pro II affecte par défaut la voie 7 à l’USB 1, la voie 8 à l’USB 1 Chat et la voie 9 à l’USB 2. Vérifiez sur l’écran de la console que la voie existe avec l’entrée USB, qu’elle n’est pas coupée, et que la sortie que vous écoutez (casque, enceintes) la reçoit.' },
					{ p: 'Une sortie peut porter le mixage principal (Main Mix), un mix-minus ou un mixage personnalisé (Custom). Le mix-minus est actif par défaut pour USB Chat, USB 2 et CallMe : la source est retirée de ce qu’on lui renvoie, pour que votre correspondant ne s’entende pas. Une voie peut donc sembler muette alors que tout va bien.' },
					{ p: 'Cette étape est la même sur n’importe quel ordinateur, et les guides de RØDE l’expliquent ([voies et sorties](https://rode.com/en-au/user-guides/rodecaster-pro-ii/setting-up-the-mixer-and-assigning-channels), en anglais).' }
				]
			},
			{
				id: 'other',
				title: 'Si la console ne répond plus',
				blocks: [
					{ p: 'Si les faders et les boutons ont cessé de répondre après qu’un programme a réglé la console, c’est un autre problème : elle s’est figée. Voir [éviter que la console se fige](guide:linux#blocage).' }
				]
			},
			{
				id: 'sources',
				title: 'Les sources',
				blocks: [
					{
						ul: [
							'Les identifiants USB : les notes de protocole du projet (`docs/protocol/values.md`, « Models and USB ids »).',
							'Les noms, les profils et les voies : un relevé anonymisé du graphe PipeWire d’une Pro II (`pw-dump`), gardé parmi les fichiers de test du projet (`crates/computer/tests/fixtures/dynamic.json`).',
							'Les réglages par défaut de la console : les guides d’utilisation de RØDE, lus par le projet en décembre 2026 ([voies et sorties](https://rode.com/en-au/user-guides/rodecaster-pro-ii/setting-up-the-mixer-and-assigning-channels), [connexions USB](https://rode.com/en-au/user-guides/rodecaster-pro-ii/a-guide-to-setting-up-usb-connections-on-the-rodecaster-pro-ii), [périphériques virtuels](https://rode.com/en-hr/user-guides/rodecaster-pro-ii/virtual-devices), tous en anglais).',
							'Linux : [l’article d’aide de RØDE sur Linux](https://help.rode.com/hc/en-us/articles/9028082796175-Are-R%C3%98DE-USB-Products-Supported-on-Linux-Computers), en anglais, qui dit que la reconnaissance et le fonctionnement ne sont pas garantis.'
						]
					}
				]
			}
		],
		questions: [
			['Ma RODECaster Pro 2 n’apparaît pas sous Linux. Par où commencer ?', 'Lancez `lsusb -d 19f7:`. S’il affiche la console, l’ordinateur la voit et le problème est dans le système audio ou sur la console. S’il n’affiche rien, regardez d’abord le câble, le port et l’ordinateur.'],
			['`lsusb` affiche 19f7:0026. Pourquoi rien ne marche comme prévu ?', 'Le câble est dans le port USB 2, qui n’est qu’une seconde carte son. Branchez-le sur le port USB 1 pour avoir le multipiste et les données de la console.'],
			['La console est listée mais je n’entends rien. Que faire ?', 'Choisissez « RODECaster Pro II System » comme sortie de votre système, puis vérifiez sur la console que la voie USB 1 est affectée, non coupée et envoyée vers la sortie que vous écoutez.'],
			['Quelles configurations ont été essayées ?', 'Une seule : PipeWire 1.6.12, avec une console au micrologiciel 1.7.7. PulseAudio seul, un PipeWire plus ancien, les autres distributions et les trois autres modes USB restent à essayer.'],
			['Est-ce la même chose qu’une console figée ?', 'Non. Une console figée ne répond plus à ses propres boutons, après qu’un programme l’a réglée. Ici, les boutons marchent, mais l’ordinateur ne voit pas la console ou aucun son ne passe.']
		]
	},

	obs: {
		slug: 'rodecaster-obs-multipiste-pipewire',
		title: 'Piloter un show OBS depuis la console',
		seoTitle: 'Piloter un show OBS depuis la console',
		description: 'Changer de scène OBS depuis les pads d’une RODECaster Pro 2, envoyer l’aperçu à l’antenne, allumer la scène en cours et régler un volume d’OBS avec un fader.',
		summary: 'Les scènes sur les pads, le mode studio avec un pad Take, un tally et un fader qui règle un volume d’OBS. Puis, sous Linux, chaque fader sur sa piste.',
		lead: `Avec ${NAME} 0.7.0, la ${COMPATIBLE} sert de petit mélangeur vidéo pour OBS. Les pads sont les boutons de scène, un pad envoie l’aperçu à l’antenne, le pad de la scène à l’antenne s’allume, et un fader peut régler le volume d’une entrée d’OBS. ${NAME} parle au serveur WebSocket intégré à OBS depuis la version 28 : il n’y a rien à installer dans OBS. L’application de RØDE ne pilote pas OBS. La dernière partie de cette page, pour Linux, montre comment enregistrer chaque fader sur sa propre piste.`,
		credit: `Écrit par Baptiste Gosselin pour ${NAME} 0.7.0. Les requêtes envoyées à OBS ont été vérifiées sur le protocole d’OBS 32.1.1. Le pilotage d’OBS n’a pas encore été essayé avec une vraie console. La partie multipiste a été vérifiée le 16 décembre 2026 sur une ${COMPATIBLE} au micrologiciel 1.7.7, avec PipeWire 1.6.12.`,
		published: '2026-12-16',
		modified: '2026-12-19',
		sections: [
			{
				id: 'server',
				title: '1. Activer le serveur WebSocket dans OBS',
				blocks: [
					{ p: 'Il faut OBS 28 ou plus récent. Le serveur fait déjà partie d’OBS, et il est désactivé par défaut. Les noms des menus ci-dessous sont ceux d’OBS en anglais.' },
					{
						ol: [
							'Dans OBS, ouvrez Tools, puis WebSocket Server Settings.',
							'Cochez Enable WebSocket server. Le port est 4455 tant que vous ne le changez pas.',
							'Si OBS tourne sur l’ordinateur où vous utilisez OpenStentor, un mot de passe est facultatif. Si OBS tourne sur un autre ordinateur, mettez-en un.',
							'Le bouton Show Connect Info affiche l’adresse et le mot de passe, à copier.'
						]
					},
					{ p: 'Le protocole est décrit dans [la documentation d’obs-websocket](https://github.com/obsproject/obs-websocket/blob/master/docs/generated/protocol.md) (en anglais).' }
				]
			},
			{
				id: 'connect',
				title: '2. Dire à OpenStentor où est OBS',
				blocks: [
					{
						ol: [
							'Ouvrez la page OBS. Sur l’onglet Scènes et pads, la première ligne, « Commander OBS », a un interrupteur, éteint par défaut, et une touche « Connexion ».',
							'Appuyez sur « Connexion ». Dans « Adresse d’OBS », saisissez l’adresse sous la forme `host:port`, par exemple `192.168.1.20:4455`. Laissée vide, elle veut dire cet ordinateur, port 4455. Appuyez sur « Appliquer ».',
							'Dans « Mot de passe d’OBS », saisissez le mot de passe du serveur s’il en a un, et appuyez sur « Appliquer ». Il est gardé dans un fichier que vous seul pouvez lire, jamais dans un journal. « L’oublier » le supprime.',
							'Activez « Commander OBS ».'
						]
					},
					{ p: 'La page dit avec des mots où en est la connexion. Si OBS est fermé, OpenStentor réessaie tout seul, après 1, 2, 4 et 8 secondes puis toutes les 15 secondes. Il n’attend jamais OBS, donc l’interface ne se fige pas.' }
				]
			},
			{
				id: 'scenes',
				title: '3. Choisir la banque et les scènes',
				blocks: [
					{ p: 'Si vos pads sont des pads vidéo, passez à [l’étape 7](#video) : celle-ci ne vous sert pas. Pour des pads ordinaires, activez « Scènes sur les pads ordinaires », puis choisissez une banque de la console et une scène pour chaque pad voulu. Rien ne s’assigne tout seul ; « Remplir dans l’ordre d’OBS » prend les premières scènes, dans l’ordre où OBS les liste.' },
					{ p: 'Seul un pad de déclenchement peut le faire, car seul un pad de déclenchement envoie un message auquel OpenStentor peut répondre. La page dit, parmi les pads à qui vous avez donné une scène, lesquels sont vides et lesquels font autre chose.' },
					{
						ul: [
							'« Transformer les pads vides en pads de déclenchement » crée un pad de déclenchement à chaque place vide qui a une scène. Il ne change jamais un pad qui a un son ou un effet.',
							'Un pad reçoit sa scène dès que vous la choisissez, et les liaisons MIDI des Réglages s’activent. Un pad qui fait déjà autre chose est laissé tel quel, et nommé.',
							'La touche « Tester » à côté d’un pad fait ce que fait le pad.'
						]
					},
					{ note: '« Transformer les pads vides en pads de déclenchement » écrit dans la console, comme choisir le type d’un pad vide dans la page Pads. Sauvegardez votre configuration avant, comme pour tout changement.' }
				]
			},
			{
				id: 'studio',
				title: '4. Mode studio, pad Take et transition',
				blocks: [
					{ p: 'En mode studio, OBS montre un aperçu à côté de la scène à l’antenne. Quand le mode studio est activé, un pad de scène met sa scène en aperçu et le pad Take met l’aperçu à l’antenne. Quand il est désactivé, un pad de scène met sa scène à l’antenne tout de suite.' },
					{
						ul: [
							'« Pad Take » : choisissez le pad qui met l’aperçu à l’antenne. En dehors du mode studio, OBS le refuse, et OpenStentor le dit avec des mots.',
							'« Transition » : Comme dans OBS, Coupure ou Fondu. « Comme dans OBS » ne touche pas à la transition que vous y avez choisie. Pour un fondu, réglez sa longueur dans « Durée du fondu », en millisecondes.',
							'OpenStentor trouve la transition par son genre, donc le nom de vos transitions et la langue d’OBS n’ont pas d’importance.'
						]
					}
				]
			},
			{
				id: 'tally',
				title: '5. Tally : voir la scène à l’antenne',
				blocks: [
					{ p: 'Sur la page, le pad de la scène à l’antenne a un voyant rouge, « À l’antenne », et le pad en aperçu un voyant vert, « Aperçu ».' },
					{ p: '« Allumer les pads selon la scène à l’antenne » fait de même sur la console : le pad à l’antenne devient rouge et le pad en aperçu vert. La console ne peut pas atténuer un pad, donc les autres gardent leur couleur. C’est désactivé par défaut. Les couleurs que les pads avaient reviennent quand vous l’éteignez, quand OBS disparaît et quand vous quittez OpenStentor, et au démarrage suivant si OpenStentor a été tué.' }
				]
			},
			{
				id: 'fader',
				title: '6. Un fader qui règle le volume d’une entrée d’OBS',
				blocks: [
					{ p: '« Volumes d’OBS sur les faders virtuels » relie chaque fader virtuel de la console à une entrée d’OBS. Quand vous bougez le fader, le volume de cette entrée suit, de -100 à +26 dB, la plage d’OBS.' },
					{ p: 'Un fader physique n’est jamais déplacé ainsi, et rien n’est écrit dans la console. Rien n’est envoyé dans les premiers instants après la connexion de la console, donc lire les faders ne bouge jamais OBS.' }
				]
			},
			{
				id: 'video',
				title: '7. Pads vidéo',
				blocks: [
					{ p: 'La console a des pads vidéo (Camera, Scene, Media, Overlay, Control), faits pour une RØDECaster Video. Sans elle, « Les pads vidéo pilotent OBS » (désactivé par défaut) leur donne un sens dans OBS : les touches Camera et Scene mettent à l’antenne la scène que vous avez choisie, les touches Media relancent ou arrêtent une source média, les touches Overlay montrent ou cachent une source, et les touches Control font un fondu au noir, prennent l’aperçu ou font un cut. Rien n’est assigné tant que vous n’avez pas choisi. « Prendre les scènes d’OBS dans leur ordre » le fait pour vous : Caméra 1 prend la première scène, Caméra 2 la deuxième.' },
					{
						ul: [
							'« Faire de la banque 8 la banque vidéo » transforme les pads vides de la banque 8 en pads vidéo. Un pad d’un autre genre est laissé tel quel.',
							'« Afficher les noms d’OBS sur la console » renomme les pads vidéo d’après leur scène ou leur source, sauf ceux que vous avez nommés vous-même.',
							'« Allumer les pads vidéo selon la scène à l’antenne » les colore comme le tally. C’est non testé, car les pads vidéo n’ont pas de couleur de palette à eux.'
						]
					}
				]
			},
			{
				id: 'actions',
				title: '8. D’autres pads pour OBS',
				blocks: [
					{ p: 'Dans l’éditeur d’un pad, sous « Commander OBS », il y a plus que la scène :' },
					{
						table: {
							head: ['Action du pad', 'Ce qu’elle fait'],
							rows: [
								['Changer de scène dans OBS', 'Met une scène à l’antenne.'],
								['Démarrer ou arrêter l’enregistrement dans OBS', 'Le même pad démarre, puis arrête.'],
								['Démarrer ou arrêter la diffusion dans OBS', 'Le même pad démarre, puis arrête.'],
								['Afficher ou masquer une source dans OBS', 'Dans une scène que vous nommez. Afficher, masquer, ou inverser.'],
								['Couper ou rétablir le son d’une source dans OBS', 'Une entrée audio d’OBS. Activée, coupée, ou inversée.'],
								['Enregistrer le tampon de replay d’OBS', 'Le tampon de rediffusion doit d’abord être démarré dans OBS.'],
								['Prendre une capture d’écran dans OBS', 'Un PNG de la scène à l’antenne, dans votre dossier Images. OBS écrit le fichier, donc il doit tourner sur cet ordinateur.'],
								['Démarrer ou arrêter la caméra virtuelle d’OBS', 'Le même pad démarre, puis arrête.']
							]
						}
					},
					{ p: 'Pour en lancer plusieurs d’une seule pression, faites une composition : l’onglet Compositions de la page OBS lance une liste d’étapes (une scène OBS, un mute, un mixage, l’enregistrement) depuis un pad, un raccourci ou sa propre ligne.' }
				]
			},
			{
				id: 'dock',
				title: '9. Les scènes et les pads dans OBS',
				blocks: [
					{ p: 'Depuis la 0.8.0, l’application donne un dock à OBS : un panneau étroit qui montre les scènes, les pads de la banque avec leurs couleurs, l’enregistreur de la console et une touche pour couper chaque voie. Vous menez l’émission sans quitter OBS.' },
					{
						ol: [
							'Sur la page OBS de l’application, activez « Dock dans OBS » et appuyez sur « Copier ».',
							'Dans OBS, ouvrez Docks, puis Docks de navigateur personnalisés.',
							'Donnez un nom au dock, collez l’adresse et cliquez sur Appliquer.'
						]
					},
					{ p: 'Le dock ne répond que sur cet ordinateur, et son adresse contient une clé secrète : ne la montrez pas à l’antenne. « Nouvelle adresse » la remplace et coupe les docks ouverts. Sous Linux avec Wayland, OBS n’a pas de docks de navigateur : collez l’adresse dans une fenêtre de navigateur. Il a été essayé dans OBS 32.2 avec la console simulée, pas encore avec une vraie.' }
				]
			},
			{
				id: 'trouble',
				title: 'Quand quelque chose ne répond pas',
				blocks: [
					{
						table: {
							head: ['Ce que vous voyez', 'Ce qu’il faut vérifier'],
							rows: [
								['La page dit qu’OBS ne répond pas', 'OBS est fermé, ou son serveur est désactivé (étape 1), ou l’adresse ou le port est faux. Un autre ordinateur peut avoir besoin que son pare-feu laisse passer le port.'],
								['Un mot de passe est refusé', 'Saisissez-le de nouveau dans « Mot de passe d’OBS ». Le laisser vide ne marche que si le serveur d’OBS n’a pas de mot de passe.'],
								['Une scène n’existe pas', 'Le nom doit être celui qu’OBS affiche. Choisissez-le dans la liste que l’éditeur charge depuis OBS plutôt que de le saisir.'],
								['Le pad Take est refusé', 'Le mode studio est désactivé dans OBS.'],
								['Un pad ne fait rien', 'Ce n’est pas un pad de déclenchement, les liaisons MIDI sont désactivées, « Commander OBS » est désactivé, ou OpenStentor ne tourne pas. Cela ne marche que tant qu’OpenStentor tourne.'],
								['Les pads ne s’allument pas', '« Allumer les pads selon la scène à l’antenne » est désactivé, ou vous êtes en mode simple.']
							]
						}
					},
					{ p: 'Un problème n’est dit qu’une fois. Il n’est pas redit tant qu’une requête n’a pas réussi ou qu’un réglage n’a pas changé.' }
				]
			},
			{
				id: 'checked',
				title: 'Ce qui a été vérifié',
				blocks: [
					{
						ul: [
							'Les requêtes et les réponses suivent le protocole d’OBS 32.1.1.',
							'Aucune vraie console n’a encore piloté OBS. OBS sur un autre ordinateur, OBS en Flatpak et OpenStentor sous Windows et macOS n’ont pas non plus été essayés.',
							'Les pads de scène, le Take, le fondu et le tally restent à voir dans un vrai show.'
						]
					}
				]
			},
			{
				id: 'console',
				title: 'Multipiste sous Linux : mettre la console en mode multipiste',
				blocks: [
					{ p: 'Activez le multipiste et choisissez l’entrée USB 1 étendue dans les réglages USB de la console (Outputs, Multitrack, USB, d’après le guide de RØDE). La console revient sur le bus USB avec un autre identifiant. Vérifiez-le :' },
					{ code: 'lsusb -d 19f7:' },
					{ p: 'Vous devez voir `19f7:0094`, c’est-à-dire le multipiste actif, avant ou après le fader, avec l’entrée étendue. C’est dans ce mode que le relevé a été fait. La différence entre avant-fader et après-fader n’a pas été comparée. Dans les trois autres modes (`0037`, `0092`, `0078`), les périphériques portent peut-être d’autres noms.' },
					{ p: 'RØDE documente un flux multipiste de 16 voies pour ses pilotes sous Windows et macOS : le mixage, les quatre entrées XLR ou TRS, le Bluetooth, les pads, puis USB Main, USB Chat et USB Secondary. Depuis le micrologiciel 1.7.3, les notes de version de RØDE disent que le multipiste suit la disposition de la table de mixage. Les entrées ci-dessous ont été relevées dans PipeWire avec le micrologiciel 1.7.7, et leur disposition est différente de celle à 16 voies.' }
				]
			},
			{
				id: 'inputs',
				title: 'Multipiste sous Linux : les dix entrées',
				blocks: [
					{ p: 'Dans le profil `HiFi` de la carte, PipeWire liste ces entrées stéréo pour la console. Les voies USB sont comptées à partir de 1 ; ALSA les appelle AUX0 à AUX19.' },
					{
						table: {
							head: ['Entrée', 'Voies USB', 'Fin du nom du nœud'],
							rows: [
								['`RODECaster Pro II Main`', '1 et 2', '`HiFi__Line15__source`'],
								['`RODECaster Pro II Fader 1`', '3 et 4', '`HiFi__Line12__source`'],
								['`RODECaster Pro II Fader 2`', '5 et 6', '`HiFi__Line10__source`'],
								['`RODECaster Pro II Fader 3`', '7 et 8', '`HiFi__Line8__source`'],
								['`RODECaster Pro II Fader 4`', '9 et 10', '`HiFi__Line6__source`'],
								['`RODECaster Pro II Fader 5`', '11 et 12', '`HiFi__Line5__source`'],
								['`RODECaster Pro II Fader 6`', '13 et 14', '`HiFi__Line4__source`'],
								['`RODECaster Pro II Virtual Fader 1`', '15 et 16', '`HiFi__Line3__source`'],
								['`RODECaster Pro II Virtual Fader 2`', '17 et 18', '`HiFi__Line2__source`'],
								['`RODECaster Pro II Virtual Fader 3`', '19 et 20', '`HiFi__Line1__source`']
							]
						}
					},
					{ p: 'Une autre entrée, « RODECaster Pro II Microphone » (`HiFi__Mic__source`), appartient à la seconde interface audio de l’USB 1 et porte les appels, avec la sortie « RODECaster Pro II Chat ». Le nom complet d’un nœud commence par `alsa_input.usb-R__DE_RODECaster_Pro_II_` suivi du numéro de série de votre console ; le nom que montrent les applications est celui de la première colonne. Pour les lister :' },
					{ code: 'wpctl status' },
					{ p: 'Les noms viennent de la configuration de la carte. Il reste à vérifier, en envoyant un signal sur chaque fader l’un après l’autre, que chaque paire porte bien le fader du même nom.' }
				]
			},
			{
				id: 'tracks',
				title: 'Multipiste sous Linux : les enregistrer dans OBS (pas encore essayé)',
				blocks: [
					{ note: 'OBS n’a pas encore été lancé avec cette console sous Linux, ni en version native ni en Flatpak. Les étapes ci-dessous devraient marcher, mais personne ne les a testées.' },
					{
						ol: [
							'Dans OBS, ajoutez une source de capture audio pour chaque fader voulu, en prenant son entrée dans PipeWire, et choisissez l’entrée par son nom : « RODECaster Pro II Fader 1 », et ainsi de suite.',
							'Dans les réglages audio d’OBS, donnez une piste à chaque source, puis choisissez d’enregistrer toutes ces pistes. La documentation d’OBS explique comment.',
							'Réglez OBS sur 48 kHz, la fréquence que la fiche technique de RØDE donne pour la console (24 bits).',
							'Enregistrez quelques secondes avec un signal sur un seul fader à la fois, et vérifiez que chaque piste ne porte que ce fader.'
						]
					},
					{ p: 'Depuis la 0.7.0, il y a plus simple : activez « Proposer chaque voie aux autres logiciels » (page Ordinateur, onglet Canaux virtuels, en bas). Chaque voie apparaît alors dans OBS comme un micro à part, nommé comme dans l’application, par exemple `RØDECaster: Alice`, et rien d’autre ne bouge. C’est écrit, pas encore essayé.' },
					{ p: 'RØDE a aussi une page sur OBS et le multipiste, écrite pour la Duo et son pilote sous Windows et macOS : [How to use your RØDECaster Pro II Duo with OBS Multitrack](https://help.rode.com/hc/en-us/articles/6798161158671) (en anglais).' }
				]
			},
			{
				id: 'untried',
				title: 'Multipiste : ce qui n’a pas été essayé',
				blocks: [
					{
						ul: [
							'OBS lui-même, en version native ou en Flatpak, et tout autre enregistreur (Ardour, Audacity, Reaper).',
							'Les trois autres modes USB, et la différence entre avant-fader et après-fader.',
							'Un signal sur chaque paire de voies, un fader après l’autre.',
							'Un autre PipeWire que 1.6.12, PulseAudio seul, et toute autre distribution.'
						]
					},
					{ p: 'Pendant les essais, enregistrer du son n’a jamais figé la console. Ce sont les programmes qui la règlent qui peuvent le faire : voir [comment l’éviter](guide:linux#blocage). Si les entrées ci-dessus n’apparaissent pas, lisez [la console absente ou muette](guide:detect).' }
				]
			},
			{
				id: 'sources',
				title: 'Les sources',
				blocks: [
					{
						ul: [
							'Les noms, le profil et les paires de voies : un relevé anonymisé du graphe PipeWire d’une Pro II (`pw-dump`), gardé parmi les fichiers de test du projet (`crates/computer/tests/fixtures/dynamic.json`). Il a été fait dans le mode `19f7:0094` avec PipeWire 1.6.12.',
							'Les identifiants USB et les modes multipiste : les notes de protocole du projet (`docs/protocol/values.md`).',
							'RØDE : le [guide des connexions USB](https://rode.com/en-au/user-guides/rodecaster-pro-ii/a-guide-to-setting-up-usb-connections-on-the-rodecaster-pro-ii), les [notes de version du micrologiciel](https://update.rode.com/notes/rcp2/) et la fiche technique de la console, tous en anglais.'
						]
					}
				]
			},
		],
		questions: [
			['Puis-je enregistrer chaque fader d’une RODECaster Pro 2 sur sa piste dans OBS sous Linux ?', 'Ça devrait marcher, car PipeWire présente chaque fader comme une entrée stéréo à part, et OBS peut les prendre une par une. Ces entrées ont été relevées sur une vraie console, mais OBS n’a pas encore été essayé.'],
			['Faut-il le pilote de périphériques virtuels de RØDE sous Linux ?', 'Non, ce pilote est pour Windows et macOS. Sous Linux, les entrées sont des voies USB ordinaires, que PipeWire trouve tout seul.'],
			['Pourquoi ne vois-je pas dix entrées ?', 'Vérifiez que `lsusb -d 19f7:` affiche `19f7:0094`, c’est-à-dire multipiste actif avec l’entrée étendue, et que la carte est sur son profil `HiFi` ([les vérifications](guide:detect)). Les autres modes n’ont pas été relevés.'],
			['Quelle entrée porte tout le mixage ?', '« RODECaster Pro II Main », la sortie Main de la console, sur les voies USB 1 et 2.'],
			['Dois-je installer quelque chose dans OBS ?', 'Non. OBS 28 et suivants ont le serveur WebSocket intégré. Il suffit de l’activer, dans Tools, WebSocket Server Settings.'],
			['OBS peut-il tourner sur un autre ordinateur ?', 'L’adresse accepte `host:port`, donc cela devrait marcher. Personne ne l’a encore essayé. Mettez alors un mot de passe, et laissez passer le port dans son pare-feu.'],
			['Pourquoi un pad ne fait-il rien ?', 'Seul un pad de déclenchement peut piloter OBS, et OpenStentor doit tourner avec « Commander OBS » activé. [Les vérifications](#trouble) passent en revue les autres causes.'],
			['L’application de RØDE fait-elle cela ?', 'Non. L’application de RØDE ne pilote pas OBS, et elle n’existe pas pour Linux.']
		]
	},

	phone: {
		slug: 'commander-la-console-depuis-un-telephone',
		title: 'Commander la console depuis un téléphone',
		seoTitle: 'Commander la console depuis un téléphone',
		description: 'Bouger les faders, appuyer sur les pads et enregistrer depuis un téléphone ou une tablette du même réseau, avec OpenStentor 0.7.0 : activation et appairage.',
		summary: 'Une page pour un téléphone ou une tablette de votre réseau : faders, coupures, pads et enregistreur, après appairage avec un code à 6 chiffres.',
		lead: `Avec ${NAME} 0.7.0, un téléphone ou une tablette du même réseau peut ouvrir une page qui bouge les faders, appuie sur les pads et lance l’enregistrement de la ${COMPATIBLE}. Il n’y a rien à installer sur le téléphone, sous Android comme sous iOS. C’est désactivé tant que vous ne l’activez pas. L’application de RØDE n’a pas de page de ce genre.`,
		credit: `Écrit par Baptiste Gosselin pour ${NAME} 0.7.0, d’après la documentation et le code du projet. La page n’a pas encore été essayée avec une vraie console.`,
		published: '2026-12-18',
		modified: '2026-12-19',
		sections: [
			{
				id: 'on',
				title: '1. L’activer',
				blocks: [
					{ p: 'Dans Réglages, sous « Contrôle à distance », activez « Commande à distance depuis un téléphone ou une tablette ». Les Réglages affichent alors l’adresse de la page, qui ressemble à ceci :' },
					{ code: 'http://192.168.1.20:9173/remote' },
					{ p: 'Le nombre après les deux-points est le port, 9173 tant que vous ne le changez pas dans « Port de la commande à distance ». Cette page est servie sur toutes les adresses de l’ordinateur, parce que le téléphone est un autre appareil. Tout le reste d’OpenStentor reste sur l’ordinateur.' }
				]
			},
			{
				id: 'pair',
				title: '2. Appairer le téléphone',
				blocks: [
					{
						ol: [
							'Sur le téléphone, ouvrez cette adresse dans le navigateur.',
							'La page demande un code. Tapez celui à 6 chiffres que les Réglages montrent sous « Code d’appairage ».',
							'Le téléphone est appairé. Il garde une clé dans son navigateur : vous ne retapez pas le code.'
						]
					},
					{ p: 'Un code ne sert qu’une fois, pendant 10 minutes. Après 5 essais faux, il ne marche plus et les Réglages en montrent un nouveau. « Nouveau code » en fabrique un à tout moment.' }
				]
			},
			{
				id: 'page',
				title: 'Ce que la page offre',
				blocks: [
					{
						ul: [
							'L’enregistreur : démarrer, arrêter, un marqueur et le temps.',
							'Les neuf faders : des touches de coupure et d’écoute pour chacun, un curseur sur les virtuels, et le niveau des physiques, qui est affiché et ne peut pas être déplacé.',
							'Les pads de la banque, dans leurs couleurs, avec la banque précédente et la suivante. Un pad qui ne joue que tant qu’on le tient joue tant que votre doigt est dessus.'
						]
					},
					{ p: 'La page suit l’aspect clair ou sombre du téléphone et parle la langue de l’application. Les mêmes règles que dans l’application s’appliquent : une touche de l’enregistreur ne marche que dans le bon état.' }
				]
			},
			{
				id: 'safety',
				title: 'La sécurité, en clair',
				blocks: [
					{
						ul: [
							'Seul un appareil du même réseau peut atteindre la page. Elle n’est pas faite pour internet : n’ouvrez pas le port sur votre box.',
							'Un appareil doit être appairé avec le code avant de pouvoir faire quoi que ce soit. Jusqu’à 16 appareils peuvent être appairés.',
							'Le trafic est en HTTP simple. Toute personne du même réseau peut le lire. Utilisez un réseau de confiance, pas un Wi-Fi public.',
							'L’ordinateur ne garde qu’une empreinte de chaque clé, dans un fichier que vous seul pouvez lire.',
							'Un téléphone appairé ne peut faire que ce que la page montre. Il n’atteint pas le reste de l’interface de commande d’OpenStentor.'
						]
					},
					{ p: 'Pour oublier les téléphones, appuyez sur « Oublier les appareils appairés » dans les Réglages. Cela les efface et ferme les pages ouvertes. Pour tout arrêter, désactivez l’interrupteur : plus rien n’écoute.' }
				]
			},
			{
				id: 'problems',
				title: 'Si la page ne s’ouvre pas',
				blocks: [
					{
						ul: [
							'OpenStentor doit tourner, avec l’interrupteur activé.',
							'Le téléphone doit être sur le même réseau. Un Wi-Fi invité garde souvent ses appareils à l’écart les uns des autres.',
							'Tapez l’adresse exactement comme les Réglages la montrent, avec `http://` et non `https://`.',
							'Un pare-feu de l’ordinateur peut bloquer le port. Si les Réglages disent « Activé, n’écoute pas », choisissez un autre port dans « Port de la commande à distance ».'
						]
					}
				]
			}
		],
		questions: [
			['Faut-il une application sur le téléphone ?', 'Non. La page s’ouvre dans le navigateur, sous Android comme sous iOS.'],
			['Cela marche-t-il hors de chez moi ?', 'Non. C’est fait pour un téléphone du même réseau que l’ordinateur, et il ne faut pas l’ouvrir sur internet.'],
			['Quelqu’un sur mon Wi-Fi peut-il prendre la main sur la console ?', 'Pas sans le code, et un code ne sert qu’une fois. Mais le trafic n’est pas chiffré : quelqu’un sur le même réseau pourrait lire ce que le téléphone envoie. Utilisez un réseau de confiance.'],
			['L’application de RØDE fait-elle cela ?', 'Non. L’application de RØDE n’a pas de page pour un téléphone ou une tablette, et n’existe pas pour Linux.']
		]
	},

	radio: {
		slug: 'diffuser-la-console-sur-une-radio',
		title: 'Diffuser la console sur une radio en ligne',
		seoTitle: 'Diffuser la console sur une radio en ligne',
		description: 'Envoyez le mixage d’une RODECaster Pro 2 vers Icecast, SHOUTcast ou AzuraCast depuis l’ordinateur avec OpenStentor 0.7.0 : une adresse, un test, l’antenne.',
		summary: 'Le mixage de la console envoyé vers Icecast, SHOUTcast ou AzuraCast depuis l’ordinateur : une adresse à coller, un test, puis l’antenne.',
		lead: `Avec ${NAME} 0.7.0, l’ordinateur envoie le mixage de la ${COMPATIBLE} vers un serveur de radio : Icecast, SHOUTcast ou une station AzuraCast. Le son est lu par le câble USB, encodé sur l’ordinateur et envoyé d’ici. Rien ne passe par le cloud de RØDE, rien n’est écrit dans la console, et rien ne part avant que vous appuyiez sur « Passer à l’antenne ». Tout se trouve dans la page Diffusion, onglet Radio.`,
		credit: `Écrit par Baptiste Gosselin pour ${NAME} 0.7.0. Le 18 décembre 2026, les requêtes de l’application ont été envoyées à un vrai serveur Icecast 2.4.4, et la lecture des stations AzuraCast a été comparée à la démo publique. SHOUTcast n’a pas encore été essayé sur un vrai serveur, et aucune émission n’a encore été diffusée depuis une vraie console.`,
		published: '2026-12-18',
		modified: '2026-12-19',
		sections: [
			{
				id: 'need',
				title: 'Ce qu’il vous faut',
				blocks: [
					{
						ul: [
							'La console branchée en USB, avec son audio USB activé. La radio envoie le mixage principal de la console, ou un mixage fait sur l’ordinateur, selon votre choix.',
							'`ffmpeg` avec l’encodeur du format choisi : `libmp3lame` pour le MP3, `libopus` pour l’Opus, `aac` pour l’AAC. Sous Fedora, le paquet `ffmpeg-free` n’a pas d’encodeur MP3 : utilisez le `ffmpeg` de RPM Fusion. S’il manque, la page le dit.',
							'Un mot de passe de source : celui du serveur Icecast ou SHOUTcast, ou celui d’un compte DJ dans AzuraCast.'
						]
					}
				]
			},
			{
				id: 'simple',
				title: '1. Indiquer le serveur : coller l’adresse',
				blocks: [
					{
						ol: [
							'Ouvrez Diffusion, puis l’onglet Radio. Tant qu’aucun serveur n’est donné, la page dit « Indiquez d’abord le serveur de votre radio ci-dessous. »',
							'Dans les réglages du serveur, sous « Où diffusez-vous ? », choisissez AzuraCast, Icecast ou SHOUTcast.',
							'Collez l’adresse que votre radio vous a donnée dans « Collez l’adresse qu’on vous a donnée », puis appuyez sur « Remplir ». Les champs se remplissent tout seuls : le type, l’adresse, le port, le point de montage, l’utilisateur et le mot de passe. Appuyez sur « Enregistrer ».'
						]
					},
					{ code: 'icecast://source:motdepasse@radio.exemple:8000/live\nshoutcast://radio.exemple:8000\nhttps://radio.exemple/public/ma_station' },
					{ p: 'La troisième forme, l’adresse d’une station AzuraCast, passe les réglages sur AzuraCast. Le format par défaut est le MP3 à 128 kbit/s en stéréo : tous les serveurs l’acceptent et tous les lecteurs le lisent. Une fois enregistré, le serveur est une ligne de la liste « Serveurs », avec son état et les touches « Modifier » et « Retirer ».' }
				]
			},
			{
				id: 'air',
				title: '2. Tester, puis passer à l’antenne',
				blocks: [
					{
						ol: [
							'Dans les réglages du serveur, appuyez sur « Tester la connexion ». L’application se connecte puis se déconnecte aussitôt, sans rien diffuser, et dit avec des mots ce que le serveur a répondu. Pour SHOUTcast, elle trouve aussi si le serveur est en version 1 ou 2.',
							'En haut de l’onglet, appuyez sur « Passer à l’antenne ». La ligne du haut de la page indique alors « À l’antenne », avec une touche « Stop » qui y met fin.',
							'Pour terminer, appuyez sur « Stop ». Quitter OpenStentor arrête aussi la diffusion.'
						]
					},
					{ p: 'L’état est dit avec des mots : connexion, en direct depuis 1:23 à 128 kbit/s, « Refusé : mot de passe incorrect », « Refusé : le point de montage est déjà utilisé », ou « Le serveur est injoignable. Nouvel essai dans 8 s ». Avec plusieurs serveurs, « Passer à l’antenne sur … seulement » n’en met qu’un à l’antenne.' }
				]
			},
			{
				id: 'mix',
				title: '3. Choisir ce qui est envoyé',
				blocks: [
					{ p: 'Sous « Mixage », y compris en mode simple, la radio envoie le mixage principal de la console. Elle peut envoyer à la place un mixage fait sur l’ordinateur, par exemple sans la voie des appels et avec la musique un peu plus basse : « Créer un mixage » en crée un au nom de la radio et l’y envoie, et l’[onglet Mixages](guide:network#mixes) sert à le régler. Un niveau changé à l’antenne est suivi tout de suite, sans coupure. Tous les serveurs de la liste reçoivent le même mixage.' },
					{ p: 'Un [canal virtuel](guide:virtual) peut aussi être le mixage de la radio : vos micros, sans bruit, sans les pads.' }
				]
			},
			{
				id: 'azuracast',
				title: '4. Avec AzuraCast',
				blocks: [
					{
						ol: [
							'Dans AzuraCast, sous votre compte, créez une clé d’API. Collez-la dans « Clé d’API AzuraCast », avec l’« Adresse d’AzuraCast » du panneau. Elle est gardée dans un fichier que vous seul pouvez lire.',
							'Appuyez sur « Trouver mes stations », choisissez une « Station », puis le point de montage dont vous voulez le « Format ». Le flux prend son format et son débit.',
							'Dans la station, ouvrez Streamers/DJs et ajoutez un compte. Saisissez son nom et son mot de passe dans « Nom du compte DJ » et « Mot de passe DJ » : AzuraCast ne laisse personne relire un mot de passe DJ. La connexion va vers le port DJ de la station.'
						]
					}
				]
			},
			{
				id: 'advanced',
				title: '5. En mode avancé',
				blocks: [
					{
						ul: [
							'Le « Format audio » : MP3, Opus ou AAC, et le « Débit ». L’Opus sonne mieux à faible débit, mais seul Icecast l’accepte.',
							'« Ajouter un autre serveur » : plusieurs radios à la fois. Un encodage tourne pour chaque format et chaque débit, partagé par toutes les destinations qui l’utilisent.',
							'« Afficher le nom du son qui joue » laisse le nom du son de la table de sons prendre la place du « Nom de l’émission » pendant qu’il joue. Le « Nom de l’émission », visible aussi en mode simple, est envoyé comme titre en cours aux serveurs qui l’acceptent. Un flux Opus n’a pas de titre.',
							'« Passer à l’antenne quand la console lance l’enregistrement », désactivé par défaut : la diffusion démarre avec l’enregistreur de la console et s’arrête avec lui.'
						]
					}
				]
			},
			{
				id: 'breaks',
				title: 'Quand la connexion coupe',
				blocks: [
					{ p: 'Une destination qui perd son serveur réessaie après 2, 4, 8 et 16 secondes, puis toutes les 30 secondes. Un mauvais mot de passe ou un format refusé n’est pas réessayé : la page l’affiche, et c’est à vous de corriger. Si la console disparaît ou si `ffmpeg` s’arrête, tout s’arrête et la page dit pourquoi.' }
				]
			},
			{
				id: 'safety',
				title: 'Mots de passe',
				blocks: [
					{
						ul: [
							'Les mots de passe et la clé AzuraCast sont gardés dans des fichiers que vous seul pouvez lire, jamais dans un journal ni dans un message d’erreur.',
							'La connexion au serveur de radio n’est pas chiffrée par OpenStentor. Un mot de passe envoyé à un serveur à travers internet circule en clair, sauf si vous l’atteignez par un tunnel. Le port TLS d’Icecast n’est pas pris en charge.',
							'La clé AzuraCast part vers l’adresse que vous avez donnée : préférez une adresse en `https://`.'
						]
					}
				]
			},
			{
				id: 'systems',
				title: 'Linux, Windows et macOS',
				blocks: [
					{ p: 'La radio fonctionne de la même façon sur les trois systèmes : la console est lue par PipeWire sous Linux, et par les périphériques son de la console sous Windows et macOS, écrit et pas encore essayé là. Si la console tourne à 44,1 kHz, l’encodeur suit sa fréquence. Sous macOS, la première lecture attend l’autorisation d’utiliser le micro.' }
				]
			},
			{
				id: 'checked',
				title: 'Ce qui a été vérifié',
				blocks: [
					{
						ul: [
							'Le 18 décembre 2026, contre Icecast 2.4.4 : une source qui se connecte, un point de montage déjà utilisé refusé, un mauvais mot de passe refusé, l’ancienne méthode des serveurs d’avant la 2.4, et le titre envoyé.',
							'La liste des stations AzuraCast, comparée à celle de la démo publique.',
							'Pas encore essayé : SHOUTcast 1 et 2 sur un vrai serveur, une émission entière depuis une vraie console, et la radio sous Windows et macOS.'
						]
					}
				]
			}
		],
		questions: [
			['Le son passe-t-il par le cloud de RØDE ?', 'Non. Il est lu par le câble USB, encodé sur l’ordinateur et envoyé directement à votre serveur de radio.'],
			['Pourquoi le MP3 manque-t-il sous Fedora ?', 'Le paquet `ffmpeg-free` de Fedora n’a pas d’encodeur MP3. Installez le `ffmpeg` de RPM Fusion, ou choisissez l’Opus si votre serveur est un Icecast.'],
			['Puis-je diffuser vers deux radios à la fois ?', 'Oui, avec « Ajouter un autre serveur », en mode avancé. Deux serveurs dans le même format et au même débit coûtent un seul encodage.'],
			['Puis-je garder les appels hors de la diffusion ?', 'Oui. Faites un [mixage sur l’ordinateur](guide:network#mixes) sans la voie des appels, puis choisissez-le sous « Mixage ».']
		]
	},

	network: {
		slug: 'partager-le-son-sur-le-reseau-local',
		title: 'Partager le son de la console sur votre réseau',
		seoTitle: 'Partager le son de la console sur votre réseau',
		description: 'Écoutez une RODECaster Pro 2 sur un téléphone, une télévision ou VLC du même réseau, ou envoyez-la à une régie en RTSP ou NDI, avec OpenStentor 0.7.0.',
		summary: 'Un lien d’écoute pour tous les appareils de la maison, un mixage fait pour l’occasion, et des flux à faible latence pour une régie : RTP, RTSP, NDI.',
		lead: `Avec ${NAME} 0.7.0, l’ordinateur partage le son de la ${COMPATIBLE} avec les autres appareils du réseau : un téléphone, une télévision, un autre ordinateur, une régie. Tout est désactivé par défaut, rien ne sort vers internet, et rien n’est écrit dans la console. Tout se trouve dans la page Diffusion, onglet Réseau local : une ligne par façon d’écouter, avec son interrupteur, ce qu’il fait et pour qui, son état en toutes lettres, son adresse et « Copier l’adresse ».`,
		credit: `Écrit par Baptiste Gosselin pour ${NAME} 0.7.0, d’après la documentation et le code du projet. Rien sur cette page n’a encore été essayé avec une vraie console, et la sortie NDI n’a été essayée nulle part.`,
		published: '2026-12-18',
		modified: '2026-12-19',
		sections: [
			{
				id: 'listen',
				title: '1. Écouter sur un téléphone ou dans VLC',
				blocks: [
					{
						ol: [
							'Ouvrez Diffusion, puis l’onglet Réseau local, et activez la ligne « Écouter dans un navigateur ou VLC ».',
							'Appuyez sur « Réglages » sur cette ligne et choisissez la « Qualité » : Normal (MP3 à 128 kbit/s), Haute (MP3 à 320 kbit/s) ou Sans perte (FLAC).',
							'Appuyez sur « Copier l’adresse » et ouvrez-la sur l’autre appareil.'
						]
					},
					{ code: 'http://192.168.1.20:9174/listen' },
					{ p: 'Un navigateur, VLC, mpv, Kodi ou une télévision la lit, avec environ une seconde de retard. Sans `/listen`, l’adresse ouvre une page avec un lecteur et les étapes pour VLC et OBS. Dans OBS : ajoutez une source Média, décochez Fichier local et collez l’adresse. La ligne dit combien de personnes écoutent : « Activé, 3 à l’écoute ».' },
					{ p: 'Le MP3, l’Opus, l’AAC et le FLAC demandent `ffmpeg` ; s’il manque, la page dit comment l’installer. La première fois, Windows demande s’il faut laisser passer l’application : autorisez les réseaux privés seulement.' }
				]
			},
			{
				id: 'who',
				title: '2. Choisir qui peut écouter',
				blocks: [
					{
						ul: [
							'Par défaut, tout le monde sur votre réseau : « Tout le monde sur votre réseau ». Une adresse d’internet n’obtient jamais de réponse.',
							'« Lien privé » ajoute une clé au hasard à l’adresse : sans elle, on n’entend rien. « Créer un nouveau lien privé » en fait un autre, et l’ancienne adresse cesse de marcher.',
							'En mode avancé : « Nom d’utilisateur et mot de passe », et « Seulement ces adresses », une liste d’adresses ou de plages.'
						]
					},
					{ p: 'Un refus ne dit jamais quel contrôle a échoué. La page de la télécommande du téléphone ne propose « Écouter le mix » que lorsque l’écoute n’a ni clé, ni mot de passe, ni liste.' }
				]
			},
			{
				id: 'mixes',
				title: '3. Envoyer un mixage fait sur l’ordinateur',
				blocks: [
					{ p: 'Ce qui sort n’est pas forcément le mixage de la console. L’onglet Mixages de la page Diffusion fait des mixages à part à partir des voies du multipiste, pour envoyer exactement ce qu’il faut et laisser des voies de côté. Ce n’est pas la page Mixages de la console : rien n’y est écrit.' },
					{
						ol: [
							'Dans l’onglet Mixages, appuyez sur « Ajouter un mixage » et donnez-lui un « Nom », par exemple « Radio ».',
							'La table a une tranche par voie de la console, nommée comme dans l’application. La touche d’une tranche est allumée tant que la voie est dans le mixage ; l’appuyer retire la voie ou la remet. Bougez son fader pour le niveau ; un indicateur suit chaque voie et le mixage.',
							'Dans les réglages d’une sortie, choisissez le mixage sous « Mixage ». « Créer un mixage » fait les deux d’un coup : il crée un mixage au nom de la sortie et l’y envoie.'
						]
					},
					{ p: 'En mode avancé, chaque tranche a aussi un panoramique, et le mixage a les effets d’une voie (gain, graves, médiums et aigus, filtre passe-haut, compresseur), un « Retard (ms) », une « Sortie » mono ou stéréo et un « Limiteur » à -1 dBFS, à laisser allumé. « Écouter ici » joue le mixage sur cet ordinateur (Linux) : les micros y sont, mettez donc un casque. Un niveau qui bouge est suivi en une dizaine de millisecondes, sans couper la sortie. Seul le passage de mono à stéréo, ou la suppression du mixage, relance ce qui l’envoie.' }
				]
			},
			{
				id: 'channels',
				title: '4. En mode avancé : envoyer plusieurs voies',
				blocks: [
					{ p: '« Ce qui est envoyé » propose aussi « Mixage principal et faders 1 à 8 », ou « Une autre liste de voies », écrite avec des virgules : `main,fader-1,fader-2`. Le nombre de voies qui passent dépend de la sortie :' },
					{
						table: {
							head: ['Sortie', 'Voies'],
							rows: [
								['Écoute en MP3 ou AAC', '2 au plus'],
								['Écoute en Opus ou FLAC', '8 au plus'],
								['Écoute en WAV', 'Autant que la liste'],
								['Flux à faible latence', '64 au plus, 8 conseillées pour les récepteurs AES67'],
								['RTSP et NDI', 'Autant que la liste']
							]
						}
					},
					{ p: 'Les noms des voies sont écrits dans la description du flux, mais la plupart des lecteurs les ignorent.' }
				]
			},
			{
				id: 'rtp',
				title: '5. Un flux à faible latence pour VLC et PipeWire',
				blocks: [
					{ p: 'La ligne « Faible latence pour VLC et Linux » envoie le son non compressé vers un groupe multicast, avec environ 100 ms de retard sur la console, et l’annonce toutes les 5 secondes. PipeWire le trouve sur un autre ordinateur qui écoute ces annonces.' },
					{ p: 'VLC ne peut pas ouvrir ce flux à partir d’une adresse `rtp://`. Trois façons, affichées sur la ligne tant qu’il tourne :' },
					{
						ul: [
							'Dans VLC, Liste de lecture, Réseau local, Flux réseau (SAP).',
							'« Enregistrer un fichier pour VLC » écrit `OpenStentor.sdp` dans votre dossier Téléchargements. Dans VLC : Média, Ouvrir un fichier, choisissez-le.',
							'Quand « Écouter dans un navigateur ou VLC » est aussi activé, « Ouvrir dans VLC » est une adresse à coller dans Ouvrir un flux réseau. Elle a la même protection que les autres adresses HTTP.'
						]
					},
					{ note: 'Un flux multicast ne peut pas être protégé : tout le réseau peut le recevoir. Dans les réglages de la ligne, « Un seul ordinateur (privé) » l’envoie à une seule adresse et ne l’annonce pas.' }
				]
			},
			{
				id: 'rtsp',
				title: '6. Un flux RTSP pour une régie',
				blocks: [
					{ p: 'La ligne « Pour VLC et OBS » donne une adresse que VLC, ffplay et la source Média d’OBS (Fichier local décoché) savent ouvrir. Le son n’est pas compressé, arrive environ 100 ms après la console, et 8 lecteurs peuvent écouter à la fois, 64 au plus. En mode avancé, on peut changer le port et le chemin.' },
					{ code: 'rtsp://192.168.1.20:8554/mix' },
					{ p: 'Quand le réseau bloque l’UDP, demandez le TCP au lecteur, par exemple `vlc --rtsp-tcp rtsp://192.168.1.20:8554/mix`. « Seulement ces adresses » et « Nom d’utilisateur et mot de passe » protègent aussi le RTSP, mais le mot de passe y circule en clair, et il n’y a pas de lien privé pour lui.' }
				]
			},
			{
				id: 'ndi',
				title: '7. Le son en NDI® pour une régie (pas encore essayé)',
				blocks: [
					{ p: 'La ligne « Pour les logiciels vidéo » fait apparaître la console dans les logiciels NDI du réseau : OBS avec son module NDI, vMix, NDI Studio Monitor. La source porte le nom de l’ordinateur suivi du « Nom de la source NDI » que vous choisissez en mode avancé, par exemple « STUDIO (OpenStentor) ».' },
					{
						ul: [
							'Il faut GStreamer, son module NDI (`gst-plugin-ndi` dans certaines distributions) et l’environnement d’exécution NDI, installé depuis ndi.video. OpenStentor ne livre jamais la bibliothèque NDI.',
							'Quand une pièce manque, la page dit laquelle et l’interrupteur reste éteint.',
							'NDI ne peut pas être protégé par un mot de passe.'
						]
					},
					{ note: 'Cette sortie a été écrite d’après la documentation du module GStreamer, sans module NDI pour l’essayer. NDI® est une marque déposée de Vizrt NDI AB.' }
				]
			},
			{
				id: 'systems',
				title: 'Linux, Windows et macOS',
				blocks: [
					{ p: 'Sous Linux, et sous BSD avec PipeWire, tout marche. Sous Windows et macOS, la console est lue par ses périphériques son, un seul flux partagé par toutes les sorties : écrit, et pas encore essayé là. Les sorties réseau, les mixages faits sur l’ordinateur et l’interphone demandent la console à 48 kHz, et le disent quand elle tourne à 44,1 kHz. Sous macOS, la première lecture attend l’autorisation d’utiliser le micro. « Écouter ici » ne marche que sous Linux pour l’instant.' }
				]
			},
			{
				id: 'checked',
				title: 'Ce qui a été vérifié',
				blocks: [
					{
						ul: [
							'Rien sur cette page n’a encore tourné avec une vraie console.',
							'Reste à voir avec de vrais lecteurs : les champs RTSP dans VLC, ffplay et OBS, l’annonce lue par VLC et le fichier pour VLC, les réglages `ffmpeg` de chaque format, et la sortie NDI avec un vrai module.'
						]
					}
				]
			}
		],
		questions: [
			['Faut-il une application sur le téléphone ?', 'Non. L’adresse s’ouvre dans le navigateur, sous Android comme sous iOS.'],
			['Le son sort-il vers internet ?', 'Non. Tout reste sur le réseau local. N’ouvrez pas ces ports sur votre box.'],
			['Quel retard faut-il attendre ?', 'Environ une seconde pour l’écoute dans un navigateur, environ 100 ms pour le flux à faible latence, le RTSP et le NDI, et une vingtaine de millisecondes pour [l’interphone](guide:intercom).'],
			['Puis-je laisser une voie hors de ce qui est envoyé ?', 'Oui. Faites un [mixage sur l’ordinateur](#mixes) sans cette voie, puis choisissez-le sous « Mixage ».']
		]
	},

	intercom: {
		slug: 'interphone-avec-une-regie',
		title: 'Parler à la régie par un interphone',
		seoTitle: 'Parler à la régie par un interphone',
		description: 'Parlez avec une régie ou un autre ordinateur depuis une RODECaster Pro 2, dans les deux sens, par VBAN avec OpenStentor 0.7.0 : Voicemeeter ou un téléphone.',
		summary: 'Le son de la console vers une régie, et la voix de la régie sur une voie de la console, à une vingtaine de millisecondes, par VBAN.',
		lead: `Avec ${NAME} 0.7.0, la ${COMPATIBLE} et une régie se parlent dans les deux sens sur le réseau local, à une vingtaine de millisecondes. L’interphone utilise VBAN, le protocole de Voicemeeter et de ses applis de téléphone, et marche aussi entre deux ordinateurs qui ont ${NAME}. Il se trouve dans la page Diffusion, onglet Réseau local, avec deux lignes : « Parler à quelqu’un dans une autre pièce » et « Entendre quelqu’un dans une autre pièce ».`,
		credit: `Écrit par Baptiste Gosselin pour ${NAME} 0.7.0. L’en-tête VBAN a été comparé le 18 décembre 2026 à la spécification de VB-Audio, révision 13. Parler avec Voicemeeter et les applis VBAN n’a pas encore été essayé, ni l’interphone avec une vraie console.`,
		published: '2026-12-18',
		modified: '2026-12-19',
		sections: [
			{
				id: 'send',
				title: '1. Envoyer le son à la régie',
				blocks: [
					{
						ol: [
							'Ouvrez Diffusion, puis l’onglet Réseau local, et trouvez la ligne « Parler à quelqu’un dans une autre pièce ».',
							'Appuyez sur « Réglages » sur cette ligne et saisissez l’« Adresse de l’autre ordinateur ». Rien n’est envoyé tant qu’il n’y a pas d’adresse, et une adresse d’internet est refusée.',
							'Activez la ligne. Son état dit où elle envoie : « Activé, envoie vers … ».'
						]
					},
					{ p: 'En mode avancé, donnez un « Nom du flux » de 1 à 16 caractères : l’autre côté doit attendre le même nom. « Ce qui est envoyé » est par défaut le mixage stéréo. Ce peut être une liste de voies ou un [mixage fait sur l’ordinateur](guide:network#mixes), par exemple un retour pour la régie sans la musique.' }
				]
			},
			{
				id: 'receive',
				title: '2. Entendre la régie dans la console',
				blocks: [
					{
						ol: [
							'Sur la ligne « Entendre quelqu’un dans une autre pièce », appuyez sur « Réglages » et choisissez la « Voie de la console » : Chat par défaut. La voix de la régie a alors son propre fader sur la console.',
							'« Accepter depuis ces adresses » : vide, seule l’adresse saisie sur l’autre ligne est acceptée.',
							'Activez la ligne. Elle montre le niveau de ce qui arrive : « Activé, niveau … dB », ou « Activé, en attente de son ».'
						]
					},
					{ p: 'En mode avancé, « Nom du flux à jouer » est celui que la régie envoie, et si le son crépite, vous pouvez monter le « Tampon (ms) » : 20 par défaut, de 5 à 500. Seul le 48 kHz est joué, et la lecture se ferme seule après une seconde sans rien recevoir. Sous Linux, elle ne change jamais la sortie par défaut ni un autre flux.' }
				]
			},
			{
				id: 'other',
				title: '3. De l’autre côté',
				blocks: [
					{
						ul: [
							'Avec Voicemeeter, sous Windows : dans sa fenêtre VBAN, un flux entrant avec l’adresse de cet ordinateur et le nom que vous envoyez, et un flux sortant vers cet ordinateur, sous le nom que vous jouez, à 48 kHz.',
							'Avec une appli VBAN de téléphone : les mêmes deux noms et les mêmes deux adresses.',
							'Avec un autre ordinateur qui a OpenStentor : les mêmes réglages, avec les noms croisés.'
						]
					}
				]
			},
			{
				id: 'protect',
				title: 'Ce qui protège l’interphone',
				blocks: [
					{ p: 'VBAN n’a ni mot de passe ni chiffrement. La liste des adresses acceptées et le nom du flux sont la seule protection, et l’adresse d’un émetteur peut être falsifiée sur un réseau local : gardez l’interphone sur un réseau de confiance.' }
				]
			},
			{
				id: 'systems',
				title: 'Linux, Windows et macOS',
				blocks: [
					{ p: 'Sous Linux, la voix est jouée dans la console par `pw-cat`. Sous Windows et macOS, elle est jouée dans la sortie son de la console dont le nom porte le nom de la voie (Chat, System, Game, Music, Virtual A, Virtual B) ; quand aucune ne convient, la page liste les sorties qu’elle voit. Les deux sont écrits, pas essayés là, et demandent la console à 48 kHz.' }
				]
			},
			{
				id: 'checked',
				title: 'Ce qui a été vérifié',
				blocks: [
					{
						ul: [
							'L’en-tête des paquets, comparé à la révision 13 de la spécification VBAN : 28 octets, les fréquences d’échantillonnage dans l’ordre de la spécification, 256 échantillons et 1436 octets par paquet au plus, port 6980.',
							'Pas encore essayé : Voicemeeter, les applis de téléphone, et l’interphone avec une vraie console.'
						]
					}
				]
			}
		],
		questions: [
			['Quel retard faut-il attendre ?', 'Une vingtaine de millisecondes sur un réseau local, plus le tampon que vous choisissez.'],
			['Faut-il Voicemeeter ?', 'Non. N’importe quel logiciel VBAN convient, une appli de téléphone ou un autre ordinateur qui a OpenStentor.'],
			['Peut-on s’en servir à travers internet ?', 'Non. Une adresse d’internet est refusée, et VBAN n’a ni mot de passe ni chiffrement.'],
			['Pourquoi la voix de la régie crépite-t-elle ?', 'Le réseau ne suit pas. En mode avancé, montez le « Tampon (ms) », par exemple à 40.']
		]
	},

	guest: {
		slug: 'recevoir-un-invite-a-distance',
		title: 'Recevoir un invité à distance',
		seoTitle: 'Recevoir un invité à distance',
		description: 'Faites entrer un invité à distance sur une RODECaster Pro 2 avec un lien VDO.Ninja, ou avec Discord ou Zoom, sans compte, avec OpenStentor 0.7.0. Pas à pas.',
		summary: 'Un lien pour l’invité, sa voix sur la voie Chat, et un retour où il entend tout le monde sauf lui. Avec VDO.Ninja ou votre propre appli d’appel.',
		lead: `Avec ${NAME} 0.7.0, un invité vous rejoint depuis son navigateur avec un simple lien, sans compte et sans rien installer, et sa voix arrive sur la voie Chat de la console. L’onglet Invités de la page Diffusion fait le lien avec VDO.Ninja, un service libre et gratuit, ou vous laisse utiliser l’appli d’appel de votre choix. CallMe et le cloud de RØDE ne sont pas utilisés.`,
		credit: `Écrit par Baptiste Gosselin pour ${NAME} 0.7.0, d’après la documentation et le code du projet. Les liens suivent la documentation de VDO.Ninja. L’onglet n’a pas encore été essayé avec une vraie console.`,
		published: '2026-12-18',
		modified: '2026-12-19',
		sections: [
			{
				id: 'invite',
				title: '1. Lui envoyer un lien',
				blocks: [
					{
						ol: [
							'Ouvrez Diffusion, puis l’onglet Invités, et appuyez sur « Inviter un invité ». Une salle est créée avec un nom au hasard de 20 caractères.',
							'Copiez le « Lien pour votre invité » avec « Copier » et envoyez-le dans un message. « Lien copié » le confirme.',
							'Votre propre lien s’ouvre dans votre navigateur. Autorisez son micro.'
						]
					},
					{ p: 'L’invité n’a besoin que du lien : pas de compte, rien à installer. Il n’y a pas de code QR.' }
				]
			},
			{
				id: 'console',
				title: '2. Envoyer l’appel vers la console',
				blocks: [
					{
						ol: [
							'Dès que votre navigateur joue du son, il apparaît sous « Envoyer l’appel vers la console ». Si plusieurs navigateurs en jouent, choisissez celui qui a votre lien.',
							'Appuyez sur « Utiliser pour l’appel ».',
							'À la fin, appuyez sur « Stop » : ce qui avait été remplacé revient.'
						]
					},
					{ p: 'Le navigateur joue alors sur la voie Chat, et l’invité s’entend sur la console comme n’importe quelle autre voix. Il écoute le retour USB 1 chat, qui contient tout sauf lui : il entend tout le monde sauf lui-même. Aucune autre application n’est déplacée.' },
					{ note: 'La console doit être en mode multipiste dynamique, comme pour le reste du routage du son. L’onglet Vérifications de la page Ordinateur dit comment.' }
				]
			},
			{
				id: 'own',
				title: 'Avec votre propre appli d’appel',
				blocks: [
					{ p: '« L’appeler avec votre propre application » liste les applications qui ont du son : Discord, Zoom, Jitsi, ou un téléphone relié en Bluetooth. Choisissez la vôtre et appuyez sur « Utiliser pour l’appel ». OpenStentor ne fait que le routage ci-dessus ; l’appel reste dans l’application.' }
				]
			},
			{
				id: 'terminal',
				title: 'Depuis un terminal',
				blocks: [
					{ code: 'openstentor guest invite\nopenstentor guest invite --no-open' },
					{ p: 'La première commande affiche le lien de l’invité, puis le vôtre, et ouvre le vôtre. La seconde ne fait que les afficher.' }
				]
			},
			{
				id: 'privacy',
				title: 'Ce qui reste privé',
				blocks: [
					{
						ul: [
							'Les voix vont de navigateur à navigateur. Les serveurs de VDO.Ninja aident les deux navigateurs à se trouver, et relaient le son quand il n’y a pas de chemin direct.',
							'Le nom de la salle est le seul secret : quiconque a le lien peut entrer. Ne le donnez qu’à votre invité, et appuyez sur « Nouvelle salle » pour le changer.',
							'Ni CallMe, ni le cloud de RØDE, ni aucune inscription n’est utilisé.'
						]
					}
				]
			},
			{
				id: 'checked',
				title: 'Ce qui a été vérifié',
				blocks: [
					{
						ul: [
							'Les paramètres des liens (`room`, `director`, `showdirector`, `audioonly`, `novideo`) sont ceux que documente VDO.Ninja.',
							'Pas encore essayé : l’onglet avec une vraie console, le routage vers Chat et USB 1 chat, et un appel entier.'
						]
					}
				]
			}
		],
		questions: [
			['L’invité doit-il installer quelque chose ?', 'Non. Un navigateur récent et le lien suffisent.'],
			['Faut-il un compte VDO.Ninja ?', 'Non. VDO.Ninja ne demande aucun compte, ni à vous ni à l’invité.'],
			['Pourquoi l’invité entend-il un écho ?', 'Son navigateur n’écoute pas USB 1 chat. « Utiliser pour l’appel » règle cela pour l’application choisie ; vérifiez que c’est bien le navigateur qui a votre lien.'],
			['Puis-je utiliser Discord à la place ?', 'Oui. Choisissez Discord sous « L’appeler avec votre propre application » : la voix arrive sur Chat de la même façon.']
		]
	},
};

export const GUIDES: GuidesBundle = { words: WORDS, library: LIBRARY, indexTitle: 'Guides pour la RØDECaster Pro II sous Linux' };
