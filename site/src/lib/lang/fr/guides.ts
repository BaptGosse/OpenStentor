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
		modified: '2026-12-16',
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
							'Elle peut aussi lire un enregistrement copié et exporter des pistes en FLAC ou en MP3 avec ffmpeg.'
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
		modified: '2026-12-17',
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
					{ p: 'Dans la page Ordinateur, il y a une colonne par sortie de la console, avec la couleur de son fader. Chaque application ouverte y a une carte, avec son volume et sa coupure. Glissez la carte vers une autre colonne, ou passez par son menu. Avec « Toujours ici », l’application reviendra sur le même fader la prochaine fois. Si une application impose son périphérique, sa carte le dit et indique quel réglage changer.' },
					{ note: `Déplacer une application n’a pas encore été vérifié avec une vraie ${COMPATIBLE}. L’application ne déplace rien tant que vous ne le demandez pas.` }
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
		title: 'Enregistrer chaque fader sur sa piste dans OBS',
		seoTitle: 'Enregistrer chaque fader sur sa piste dans OBS',
		description: 'Enregistrer chaque fader d’une RODECaster Pro 2 sur sa piste dans OBS, sous Linux avec PipeWire : le mode USB à choisir et les dix entrées de la console.',
		summary: 'Les dix entrées stéréo de la console dans PipeWire, et comment les prendre dans OBS. La partie OBS n’a pas encore été essayée.',
		lead: `Sous Windows et macOS, le pilote de RØDE donne à OBS chaque fader de la ${COMPATIBLE} comme une entrée à part. Sous Linux, PipeWire le fait sans pilote : chaque fader est une entrée stéréo. Les noms et les voies USB donnés ici ont été relevés sur une vraie console, mais OBS n’a pas encore été essayé.`,
		credit: `Écrit par Baptiste Gosselin, vérifié le 16 décembre 2026 sur une ${COMPATIBLE} au micrologiciel 1.7.7. Le graphe PipeWire utilisé ici a été enregistré avec PipeWire 1.6.12. La distribution et le noyau de cette machine n’ont pas été notés.`,
		published: '2026-12-16',
		modified: '2026-12-16',
		sections: [
			{
				id: 'console',
				title: '1. Mettre la console en mode multipiste',
				blocks: [
					{ p: 'Activez le multipiste et choisissez l’entrée USB 1 étendue dans les réglages USB de la console (Outputs, Multitrack, USB, d’après le guide de RØDE). La console revient sur le bus USB avec un autre identifiant. Vérifiez-le :' },
					{ code: 'lsusb -d 19f7:' },
					{ p: 'Vous devez voir `19f7:0094`, c’est-à-dire le multipiste actif, avant ou après le fader, avec l’entrée étendue. C’est dans ce mode que le relevé a été fait. La différence entre avant-fader et après-fader n’a pas été comparée. Dans les trois autres modes (`0037`, `0092`, `0078`), les périphériques portent peut-être d’autres noms.' },
					{ p: 'RØDE documente un flux multipiste de 16 voies pour ses pilotes sous Windows et macOS : le mixage, les quatre entrées XLR ou TRS, le Bluetooth, les pads, puis USB Main, USB Chat et USB Secondary. Depuis le micrologiciel 1.7.3, les notes de version de RØDE disent que le multipiste suit la disposition de la table de mixage. Les entrées ci-dessous ont été relevées dans PipeWire avec le micrologiciel 1.7.7, et leur disposition est différente de celle à 16 voies.' }
				]
			},
			{
				id: 'inputs',
				title: '2. Les dix entrées',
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
				id: 'obs',
				title: '3. Dans OBS (pas encore essayé)',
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
					{ p: 'RØDE a aussi une page sur OBS et le multipiste, écrite pour la Duo et son pilote sous Windows et macOS : [How to use your RØDECaster Pro II Duo with OBS Multitrack](https://help.rode.com/hc/en-us/articles/6798161158671) (en anglais).' }
				]
			},
			{
				id: 'untried',
				title: 'Ce qui n’a pas été essayé',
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
			}
		],
		questions: [
			['Puis-je enregistrer chaque fader d’une RODECaster Pro 2 sur sa piste dans OBS sous Linux ?', 'Ça devrait marcher, car PipeWire présente chaque fader comme une entrée stéréo à part, et OBS peut les prendre une par une. Ces entrées ont été relevées sur une vraie console, mais OBS n’a pas encore été essayé.'],
			['Faut-il le pilote de périphériques virtuels de RØDE sous Linux ?', 'Non, ce pilote est pour Windows et macOS. Sous Linux, les entrées sont des voies USB ordinaires, que PipeWire trouve tout seul.'],
			['Pourquoi ne vois-je pas dix entrées ?', 'Vérifiez que `lsusb -d 19f7:` affiche `19f7:0094`, c’est-à-dire multipiste actif avec l’entrée étendue, et que la carte est sur son profil `HiFi` ([les vérifications](guide:detect)). Les autres modes n’ont pas été relevés.'],
			['Quelle entrée porte tout le mixage ?', '« RODECaster Pro II Main », la sortie Main de la console, sur les voies USB 1 et 2.']
		]
	}

};

export const GUIDES: GuidesBundle = { words: WORDS, library: LIBRARY, indexTitle: 'Guides pour la RØDECaster Pro II sous Linux' };
