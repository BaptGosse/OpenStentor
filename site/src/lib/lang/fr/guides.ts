import { COMPATIBLE, NAME } from '#lib/brand.ts';
import type { GuidesBundle, Library, Words } from '../types.ts';

const PARAMETER = 'usbhid.quirks=0x19f7:0x0094:0x00000400,0x19f7:0x0037:0x00000400,0x19f7:0x0092:0x00000400,0x19f7:0x0078:0x00000400';

export const WORDS: Words = {
	guides: 'Guides',
	guidesIntro: `Des pages courtes qui répondent chacune à une question sur la ${COMPATIBLE} et l’ordinateur. Elles servent, que vous installiez ${NAME} ou non.`,
	home: 'Accueil',
	onThisPage: 'Sur cette page',
	questions: 'Questions fréquentes',
	related: 'À lire ensuite',
	checkedOn: 'Dernière vérification : {date}.',
	independence: `${NAME} est un projet indépendant. Il n’est ni affilié à RØDE Microphones, ni approuvé ou pris en charge par cette société. RØDE et RØDECaster sont des marques de leur propriétaire, citées ici seulement pour dire avec quoi le logiciel fonctionne.`,
	more: 'Le reste',
	moreText: 'L’installation et l’automatisation sont dans les pages d’aide. Chaque fonction et son état sont dans la liste des fonctions.',
	status: `${NAME} est en développement. Ses fonctions sont en cours de vérification sur une vraie ${COMPATIBLE} : chaque page dit où elle en est.`,
	back: 'Tous les guides'
};

export const LIBRARY: Library = {
	linux: {
		slug: 'rodecaster-pro-2-linux',
		title: `Utiliser la ${COMPATIBLE} sous Linux`,
		seoTitle: `Utiliser la ${COMPATIBLE} sous Linux`,
		description: `La RODECaster Pro 2 fonctionne-t-elle sous Linux ? Ce qui marche sans pilote, les voies de chaque mode USB dans PipeWire, et comment éviter les blocages.`,
		summary: 'Ce qui marche sans logiciel, les modes USB, le multipiste dans PipeWire, et le blocage avec son remède.',
		lead: `En bref : le son et la carte fonctionnent, l’application de RØDE n’existe pas pour Linux. La console se présente comme une carte son USB ordinaire, et sa carte microSD comme un disque exFAT ordinaire. La RØDECaster App est faite pour Windows et macOS, et RØDE indique qu’elle ne prend pas Linux officiellement en charge. Cette page dit ce que vous pouvez faire aujourd’hui et ce qu’il faut surveiller. Elle a été écrite d’après une console en micrologiciel 1.7.7, avec PipeWire.`,
		published: '2026-12-16',
		modified: '2026-12-16',
		sections: [
			{
				id: 'at-a-glance',
				title: 'En un coup d’œil',
				blocks: [
					{
						table: {
							head: ['Ce que vous voulez', 'Sous Linux'],
							rows: [
								['Jouer du son vers la console et en enregistrer, par USB', 'Fonctionne, sans pilote'],
								['Enregistrer chaque fader sur sa piste (multipiste)', 'Fonctionne : [voir les voies](#multipiste), puis [les enregistrer dans OBS](guide:obs)'],
								['Faders, mixages, effets, pads et enregistrement sur la carte', 'Fonctionnent sur la console elle-même, avec ou sans ordinateur'],
								['Copier les enregistrements sur l’ordinateur', 'Fonctionne : [trois façons](guide:recordings)'],
								['Mettre des sons sur les pads', 'L’application de RØDE le fait sous Windows et macOS. Sous Linux : [comment](guide:pads)'],
								['Envoyer chaque application sur son fader', 'Fonctionne avec PipeWire : [comment](guide:faders)'],
								['Régler la console depuis l’ordinateur', `Pas d’application RØDE pour Linux. ${NAME} en couvre une partie : [la liste](features)`],
								['Éviter que la console se fige', 'Demande un réglage du noyau : [voir plus bas](#blocage)']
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
							'**Tout ce qui se passe sur la console.** Faders, coupures, mixages, effets, pads SMART et enregistrement sur la carte ne dépendent pas d’un ordinateur.',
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
							'**Les périphériques virtuels.** Sous Windows et macOS, le pilote de RØDE ajoute Game, Music, A et B comme sorties séparées. Sous Linux, aucun pilote n’est nécessaire : ces sorties sont de simples voies USB, voir [comment s’en servir](guide:faders).',
							`**Les mises à jour du micrologiciel.** Elles passent par l’application de RØDE. ${NAME} ne met pas le micrologiciel à jour.`
						]
					},
					{ p: `${NAME} est une application libre et gratuite qui comble une partie de ce manque, d’abord sous Linux. La [liste des fonctions](features) dit, ligne par ligne, ce qu’il fait, ce qu’il ne fait que dans les tests et ce qu’il laisse à la console.` }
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
								['Multipiste désactivé, entrée USB 1 standard', '`19f7:0037`', 'Mixage stéréo. Pas encore relevé de notre côté.'],
								['Multipiste activé (pré ou post-fader), entrée USB 1 standard', '`19f7:0092`', 'Capture multipiste. Pas encore relevé de notre côté.'],
								['Multipiste désactivé, entrée USB 1 étendue', '`19f7:0078`', 'Pas encore relevé de notre côté.'],
								['Multipiste activé, entrée USB 1 étendue', '`19f7:0094`', 'Relevé sur une vraie console : [les voies](#multipiste).'],
								['Port USB 2', '`19f7:0026`', 'Une seconde carte son. Elle n’accepte aucune commande.'],
								['Mise à jour du micrologiciel', '`19f7:0030`', 'La console se met à jour : n’y touchez pas.']
							]
						}
					},
					{ p: 'Le multipiste s’active dans les réglages de la console, sous Outputs, Multitrack, USB, d’après le guide de RØDE. Changer de mode fait quitter le bus USB à la console, qui revient avec un autre identifiant : patientez quelques secondes.' }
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
				title: 'Le blocage, et comment l’éviter',
				blocks: [
					{ p: `Lors de nos essais, jouer du son et lire la carte ne l’ont jamais provoqué. Le blocage vient des programmes qui parlent à l’interface de contrôle de la console, ce que font ${NAME} et tout outil qui règle la console depuis l’ordinateur. Dès qu’un tel programme a ouvert une session, la console signale chaque changement (un fader bougé, une coupure appuyée) et attend que l’ordinateur le lise. Si plus rien ne lit, parce que le programme s’est fermé ou a planté, la console attend indéfiniment : faders et boutons ne répondent plus avant son redémarrage.` },
					{ p: 'Le remède consiste à garder quelque chose qui lit cette interface. Linux sait le faire seul, avec un paramètre du noyau, `HID_QUIRK_ALWAYS_POLL`. Pour une Pro II, avec les quatre modes USB du tableau ci-dessus :' },
					{ code: PARAMETER },
					{
						ul: [
							'Fedora et les systèmes avec grubby : `sudo grubby --update-kernel=ALL --args="…"` avec le paramètre ci-dessus.',
							'GRUB ailleurs : ajoutez-le à `GRUB_CMDLINE_LINUX` dans `/etc/default/grub`, puis lancez `update-grub` ou `grub2-mkconfig`.',
							'systemd-boot : ajoutez-le à `/etc/kernel/cmdline`, puis réinstallez les entrées du noyau.'
						]
					},
					{ p: 'Redémarrez l’ordinateur : le noyau ne lit le paramètre qu’au démarrage. Il ne retient que quatre entrées de ce type en tout, tous périphériques confondus, et un second `usbhid.quirks` remplace le premier : fusionnez-le avec le vôtre si vous en avez un. Ne recopiez pas une liste plus longue.' },
					{ note: `Un second remède est à l’essai : un petit service qu’udev lance quand la console est branchée, qui lit ce que la console envoie et le jette. Il ne demandera ni redémarrage ni paramètre du noyau. D’ici sa publication, utilisez le paramètre. ${NAME} refuse aussi d’ouvrir la console quand aucune des deux protections n’est active, et son assistant \`openstentor-protect\` montre son plan avant de changer quoi que ce soit.` },
					{ p: 'Si la console s’est figée, redémarrez-la. Les détails sont dans la [page d’aide sur la protection contre le blocage](docs:install#freeze-protection).' }
				]
			},
			{
				id: 'where',
				title: `Où se place ${NAME}`,
				blocks: [
					{ p: `${NAME} lit la console en direct et la règle depuis l’ordinateur : voix, faders, mixages, pads, enregistrements et shows. Il fonctionne d’abord sous Linux ; les versions Windows et macOS n’ont pas encore été essayées avec une console. C’est un logiciel sous licence MPL 2.0, et il est gratuit. [Téléchargez-le](downloads) ou lisez [ce qu’il fait](features).` }
				]
			}
		],
		questions: [
			[`Existe-t-il une application officielle de RØDE pour la ${COMPATIBLE} sous Linux ?`, 'Non. La RØDECaster App existe pour Windows et macOS, et RØDE indique que ses logiciels ne sont pas officiellement pris en charge sous Linux. La console elle-même est vue comme un périphérique audio USB.'],
			['La RODECaster Pro 2 fonctionne-t-elle avec PipeWire ?', 'Oui pour le son. Sur une console en micrologiciel 1.7.7, en mode multipiste et entrée étendue, PipeWire liste six sorties stéréo et dix entrées stéréo. Nous n’avons pas encore relevé les autres modes.'],
			['Ma RODECaster Pro 2 n’apparaît pas sous Linux. Que vérifier ?', 'Utilisez un câble de données sur le port USB 1, lancez `lsusb -d 19f7:` pour voir si le système la voit, puis regardez `wpctl status`. Mettez à jour PipeWire et les profils audio du système, et essayez le profil Pro Audio de la carte. Le port USB 2 est une seconde carte son, à part. Les vérifications, une par une, sont dans [la console absente ou muette](guide:detect).'],
			['Pourquoi les faders de ma console se figent-ils ?', 'Un programme qui parlait à l’interface de contrôle de la console a cessé de la lire, et la console attend indéfiniment. Gardez quelque chose qui la lit : le paramètre du noyau de cette page s’en charge. Redémarrez la console pour en sortir.'],
			['Puis-je enregistrer chaque fader sur sa piste sous Linux ?', 'Oui. Avec le multipiste activé, chaque fader est un périphérique d’entrée à part dans PipeWire : OBS, Ardour, Reaper ou Audacity peuvent les enregistrer séparément. Les entrées sont listées dans [le guide d’OBS](guide:obs), qui dit ce que nous n’avons pas essayé.'],
			['Je viens de brancher la console. Par où commencer ?', 'Branchez-la au port USB 1 et ouvrez OpenStentor. Dès le tout premier démarrage, quand une console répond, le guide de configuration s’ouvre tout seul, en six étapes que vous pouvez chacune passer : langue et thème, la console et son micrologiciel, les microphones, les casques, l’agencement des faders, et ce qui a été réglé. Il se rouvre depuis Réglages et À propos. Rien n’est créé, effacé ni réinitialisé sur la console. C’est écrit et pas encore essayé sur une vraie console.']
		]
	},

	pads: {
		slug: 'rodecaster-sons-des-pads-depuis-ordinateur',
		title: 'Charger des sons sur les pads de la RØDECaster',
		seoTitle: 'Charger des sons sur les pads de la RØDECaster',
		description: 'Charger des fichiers WAV ou MP3 sur les pads d’une RODECaster Pro 2 depuis un ordinateur, y compris sous Linux où l’application de RØDE ne tourne pas.',
		summary: 'Ce que les pads acceptent, les façons de les charger, et comment faire sous Linux.',
		lead: `Les pads de la ${COMPATIBLE} jouent des fichiers WAV ou MP3. L’application de RØDE les charge par glisser-déposer sous Windows et macOS. Sous Linux, il faut une autre voie, et elle existe. La console enregistre aussi directement dans un pad, sans ordinateur.`,
		published: '2026-12-16',
		modified: '2026-12-17',
		sections: [
			{
				id: 'accepts',
				title: 'Ce que la console accepte',
				blocks: [
					{
						ul: [
							'Uniquement des fichiers WAV ou MP3. Le guide de RØDE le dit, et la console supprime un fichier qu’elle ne sait pas lire.',
							'Huit pads par banque et huit banques : 64 sons, rangés dans 4 Go de stockage interne.',
							'Charger un son sur un pad remplace celui qui s’y trouvait.'
						]
					},
					{ p: `La console joue du WAV stéréo en 48 kHz et 24 bits. ${NAME} convertit tout le reste pour vous. Pour le faire à la main avec ffmpeg :` },
					{ code: 'ffmpeg -i mon-son.ogg -ar 48000 -ac 2 -c:a pcm_s24le mon-son.wav' }
				]
			},
			{
				id: 'ways',
				title: 'Les façons de charger un pad',
				blocks: [
					{
						ul: [
							'**Sur la console.** Enregistrez n’importe quelle source dans un pad depuis la table de mixage. Aucun ordinateur n’est nécessaire. Voir le [guide des pads SMART](https://rode.com/en/user-guides/rodecaster-pro-ii/using-the-smart-pads) de RØDE, en anglais.',
							'**Avec l’application de RØDE,** sous Windows ou macOS : reliez la console au port USB 1 et glissez un fichier sur le pad.',
							`**Avec ${NAME},** sous Linux : la même chose, depuis la page Pads.`
						]
					},
					{ p: 'En théorie, n’importe quel gestionnaire de fichiers peut copier vers la console, puisqu’elle prête son stockage des pads comme un disque USB en mode de transfert. En pratique, RØDE ne publie pas l’organisation de ce stockage : nous déconseillons donc la copie à la main.' }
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
					{ p: 'L’application fait ensuite tout seule ce qui suit. Elle met la console en mode de transfert, attend que son stockage apparaisse comme un disque USB (elle le monte avec `udisksctl` si votre bureau ne l’a pas fait), copie le fichier dans le dossier du pad, démonte le disque et sort la console du mode de transfert.' },
					{ p: 'Elle a besoin de `ffmpeg` pour la conversion, de `udisks2` pour le montage et de `zenity` ou `kdialog` pour la fenêtre de choix du fichier. Les paquets RPM et deb les installent. Sans outil de fenêtre, la page affiche un champ pour saisir le chemin.' },
					{ note: 'Pendant le mode de transfert, l’audio et les commandes de la console sont suspendus : faites-le hors antenne. La console sort toujours du mode de transfert ensuite, même après une erreur, une annulation ou la fermeture de l’application. Si jamais elle y reste, débranchez le câble USB et rebranchez-le.' },
					{ p: `Où en est le travail : la fonction est écrite, et sa vérification sur une vraie ${COMPATIBLE} est en cours. Voir la [liste des fonctions](features) et les [résultats des tests](tests).` }
				]
			}
		],
		questions: [
			['Quels fichiers puis-je mettre sur les pads ?', 'Du WAV et du MP3. Les autres formats doivent être convertis d’abord ; l’application le fait avec ffmpeg.'],
			['Combien de sons la RODECaster Pro 2 peut-elle contenir ?', 'Soixante-quatre, un par pad : huit pads dans chacune des huit banques. Le stockage interne est de 4 Go.'],
			['Puis-je charger les pads sans l’application de RØDE ?', 'Oui. Enregistrez dans le pad sur la console, ou utilisez une application qui gère le mode de transfert de la console, comme le fait OpenStentor sous Linux.'],
			['Pourquoi le son s’arrête-t-il pendant que je charge un pad ?', 'La console suspend son audio et ses commandes en mode de transfert : c’est ainsi qu’elle prête son stockage à l’ordinateur. Tout revient dès la fin du transfert.'],
			['Un pad peut-il jouer un son qui se trouve sur l’ordinateur ?', 'Oui, avec OpenStentor : l’éditeur d’un pad à déclencheur a « Sur cet ordinateur », qui joue un son, appuie sur un raccourci ou lance une commande quand on appuie sur le pad. OpenStentor doit tourner. C’est écrit et pas encore essayé sur une vraie console.'],
			['Comment jouer un son qui n’est pas sur la console ?', 'Dans OpenStentor, la page Pads a un second côté, « Sur cet ordinateur » : une table de touches qui jouent chacune un son de votre bibliothèque, autant que vous voulez. Une touche joue depuis un clic, un pad déclencheur MIDI de la console, un raccourci clavier ou la ligne de commande, sur la sortie habituelle ou sur une voie de la console pour que le son arrive dans le stream. Rien n’est écrit sur la console. C’est écrit et pas encore essayé sur une vraie console.']
		]
	},

	recordings: {
		slug: 'rodecaster-enregistrements-vers-ordinateur',
		title: 'Copier les enregistrements de la RØDECaster',
		seoTitle: 'Copier les enregistrements de la RØDECaster',
		description: 'Trois façons de copier les enregistrements d’une RODECaster Pro 2 sur un ordinateur Linux : la carte dans un lecteur, le mode USB, ou OpenStentor.',
		summary: 'La carte dans un lecteur, le mode de transfert par USB, et une copie vérifiée fichier par fichier.',
		lead: `Les enregistrements de la ${COMPATIBLE} sont sur sa carte microSD (ou sur un disque USB), en fichiers WAV de 24 bits et 48 kHz. Vous pouvez lire la carte dans un lecteur, demander à la console de la prêter par USB, ou utiliser ${NAME}, qui vérifie aussi que chaque copie est complète.`,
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
							'Ouvrez-la dans votre gestionnaire de fichiers et copiez les fichiers. Les noyaux Linux à partir de la 5.7 lisent nativement l’exFAT de la carte ; les plus anciens demandent le paquet `exfatprogs` ou `exfat-fuse`.',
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
					{ p: 'Reliez le port USB 1 de la console à l’ordinateur. Il faut demander à la console de prêter sa carte : c’est le « mode de transfert », que l’application de RØDE déclenche sous Windows et macOS. La carte apparaît alors sur l’ordinateur comme un disque USB à part, nommé `RodeCaster`, avec le même format exFAT et les mêmes dossiers que ci-dessus.' },
					{ p: 'Tant qu’elle est prêtée, la console se comporte comme si la carte était retirée et suspend son audio : ne le faites pas pendant une émission. Si vous débranchez le câble en route, rebranchez-le et recommencez.' }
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
							'L’application demande le mode de transfert à la console, repère la carte de la console et aucun autre disque, puis la rend quand elle a fini.',
							'Elle n’écrit jamais sur la carte et n’y supprime rien.',
							'Chaque fichier est contrôlé par sa taille et son SHA-256 après la copie.',
							'Une copie interrompue reprend là où elle s’était arrêtée, et un enregistrement déjà copié est signalé comme tel.',
							'Elle peut aussi lire un enregistrement copié et exporter des pistes en FLAC ou en MP3 avec ffmpeg.'
						]
					},
					{ note: `Où en est le travail : la fonction est écrite, et sa vérification sur une vraie ${COMPATIBLE} est en cours. Si la console reste en mode de transfert, débranchez le câble USB et rebranchez-le.` }
				]
			}
		],
		questions: [
			['Où la RODECaster Pro 2 range-t-elle ses enregistrements ?', 'Sur la carte microSD, ou sur un disque USB-C, en fichiers WAV de 24 bits et 48 kHz. La console peut enregistrer sur les deux à la fois.'],
			['Faut-il l’application de RØDE pour copier les enregistrements ?', 'Non. Sortir la carte et la lire dans un lecteur ne demande rien. Pour une copie par le câble USB, une application doit demander le mode de transfert à la console.'],
			['Linux sait-il lire la carte de la console ?', 'Oui. La carte est en exFAT, que les noyaux Linux lisent sans paquet supplémentaire depuis la version 5.7.'],
			['Peut-on retirer la carte quand la console est allumée ?', 'Éjectez-la depuis le menu de la console ou éteignez d’abord la console, comme le conseille RØDE, et jamais pendant un enregistrement.']
		]
	},

	faders: {
		slug: 'rodecaster-une-application-par-fader',
		title: 'Mettre chaque appli sur son fader RØDECaster',
		seoTitle: 'Mettre chaque appli sur son fader RØDECaster',
		description: 'Envoyez le jeu, la musique et la discussion d’un ordinateur Linux sur des faders séparés d’une RODECaster Pro 2 avec PipeWire, sans toucher aux autres.',
		summary: 'Jeu, musique et discussion sur des faders séparés, avec PipeWire et sans pilote.',
		lead: `Baisser le jeu sans baisser vos amis suppose une voie pour chaque application. Sous Windows et macOS, le pilote de RØDE la fournit. Sous Linux, la ${COMPATIBLE} propose déjà ces voies comme de simples sorties USB, et PipeWire sait envoyer chaque application sur l’une d’elles.`,
		published: '2026-12-16',
		modified: '2026-12-17',
		sections: [
			{
				id: 'setup',
				title: 'Régler la console',
				blocks: [
					{ p: 'Activez le multipiste et choisissez l’entrée USB 1 étendue dans les réglages USB de la console. Elle revient alors sur le bus USB sous l’identifiant `19f7:0094`. C’est le seul mode que nous avons relevé ; les autres sont [listés ici](guide:linux#usb-modes). Vérifiez :' },
					{ code: 'lsusb -d 19f7:\nwpctl status' },
					{ p: 'Côté lecture, six sorties doivent apparaître : RODECaster Pro II System, Chat, Game, Music, Virtual A et Virtual B. Sur la console, chacune arrive comme une voie à part dans la table de mixage : donnez-lui un fader.' }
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
					{ p: 'Cela fonctionne avec PipeWire, par sa couche PulseAudio. Le déplacement dure jusqu’au redémarrage de l’application.' },
					{
						ul: [
							'**Les appels.** Utilisez la paire Chat dans les deux sens : RODECaster Pro II Chat en sortie et RODECaster Pro II Microphone en entrée de l’application d’appel. La console retire l’interlocuteur de ce qu’il entend. Nous n’avons pas encore essayé un vrai appel sous Linux.',
							'**Une application qui a choisi son propre périphérique** (certaines applications d’appel et de jeu le font) ne peut pas être déplacée de l’extérieur : changez le périphérique dans ses propres réglages.',
							'**Les boucles.** N’envoyez pas ce que la console enregistre vers ses propres sorties : vous vous entendriez.'
						]
					}
				]
			},
			{
				id: 'app',
				title: `Avec ${NAME}`,
				blocks: [
					{ p: 'La page Ordinateur montre une colonne par sortie de la console, aux couleurs de ses faders, et chaque application en cours comme une carte avec son nom, son volume et sa coupure. Glissez une carte vers une autre colonne, ou utilisez son menu. « Toujours ici » retient le choix : l’application revient sur le même fader après un redémarrage. Une application qui impose son périphérique est expliquée sur sa carte, avec le réglage à changer.' },
					{ note: `Où en est le travail : la page est écrite. Déplacer un vrai flux sur une vraie ${COMPATIBLE} reste à vérifier, et rien ne bouge tant que vous ne le demandez pas.` }
				]
			}
		],
		questions: [
			['Puis-je mettre Discord, un jeu et Spotify sur des faders séparés sous Linux ?', 'Oui, avec la console en mode multipiste étendu : ses sorties Chat, Game et Music sont de simples sorties PipeWire, et chaque application peut être envoyée sur l’une d’elles.'],
			['Faut-il le pilote de périphériques virtuels de RØDE sous Linux ?', 'Non. Ce pilote concerne Windows et macOS. Sous Linux, les voies apparaissent d’elles-mêmes.'],
			['Pourquoi une application revient-elle sur la sortie principale après un redémarrage ?', 'Un déplacement fait dans pavucontrol ou avec pactl n’est pas conservé. Le réglage « Toujours ici » d’OpenStentor le retient.'],
			['Quelle sortie utiliser pour les appels ?', 'La paire Chat, en sortie et en entrée de l’application d’appel. La console retire l’interlocuteur de son propre retour.'],
			['Puis-je donner à une voie un nom de mon choix ?', 'Sur la console, une voie porte le nom de sa source. OpenStentor vous laisse taper un nom sur la page Voies : il s’affiche partout où la voie est nommée, reste sur l’ordinateur et n’est jamais écrit sur la console.'],
			['Comment mettre un microphone sur un autre fader ?', 'Dans OpenStentor, appuyez sur « Organiser les voies » en haut de la page Voies, puis faites glisser la source sur le fader voulu, ou appuyez sur l’une puis sur l’endroit où elle va. Rien n’est écrit pendant que vous organisez. Avant d’appliquer quoi que ce soit, la page pose une question quand une source serait entendue aussitôt, et le dit pour un microphone qui pourrait provoquer un larsen. C’est écrit et pas encore essayé sur une vraie console.']
		]
	},

	detect: {
		slug: 'rodecaster-introuvable-ou-muette-linux',
		title: 'Dépanner une RØDECaster absente ou muette',
		seoTitle: 'Dépanner une RØDECaster absente ou muette',
		description: 'RODECaster Pro 2 non détectée, ou muette, sous Linux : quoi vérifier avec lsusb et wpctl, le profil et la sortie à choisir, et ce que nous n’avons pas essayé.',
		summary: 'Cinq vérifications, du port USB aux voies de la table de mixage, et ce que nous n’avons pas encore essayé.',
		lead: `Deux problèmes se partagent cette page : l’ordinateur ne voit pas du tout la console, ou il la voit et aucun son n’entre ni ne sort. Les vérifications vont du câble à la table de mixage. Elles reposent sur une seule console, une ${COMPATIBLE} au micrologiciel 1.7.7, et sur l’enregistrement de son graphe PipeWire. Chacune dit ce que nous avons vu et ce que nous n’avons pas essayé.`,
		credit: `Écrit par Baptiste Gosselin, vérifié le 16 décembre 2026 sur une ${COMPATIBLE} au micrologiciel 1.7.7. Le graphe PipeWire utilisé ici a été enregistré avec PipeWire 1.6.12. La distribution et le noyau de cette machine n’ont pas été notés : cette page n’en nomme aucun.`,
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
					{ p: 'L’identifiant du fabricant est toujours `19f7`. L’identifiant du produit dépend des réglages USB de la console. Voici ceux que vous pouvez trouver :' },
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
					{ p: 'Changer les réglages USB fait quitter le bus à la console, qui revient avec un autre identifiant : attendez avant de le lire. L’un des quatre premiers identifiants veut dire que l’ordinateur voit la console : le câble et le port ne sont pas en cause. `19f7:0026` veut dire que le câble est dans le port USB 2. Selon RØDE, seul l’USB 1 offre le multipiste et le transfert des données de la carte, et l’USB 2 est une seconde carte son à deux entrées et deux sorties ([RØDE : connexions USB](https://rode.com/en-au/user-guides/rodecaster-pro-ii/a-guide-to-setting-up-usb-connections-on-the-rodecaster-pro-ii), en anglais).' },
					{ p: 'Si `lsusb` n’affiche rien, l’ordinateur ne voit pas la console, quoi que fasse le système audio : regardez le câble, le port et l’ordinateur. Nous n’avons essayé ni câbles défectueux ni concentrateurs : nous n’en disons pas plus.' }
				]
			},
			{
				id: 'card',
				title: '2. Le système audio voit-il la carte ?',
				blocks: [
					{ code: 'wpctl status' },
					{ p: 'Sur la console que nous avons enregistrée, la carte s’appelle « RODECaster Pro II », utilise le pilote `snd_usb_audio` et porte dans ses composants l’identifiant de son mode USB (`USB19f7:0094`).' },
					{ p: 'Si `lsusb` affiche la console et que `wpctl status` n’affiche pas la carte, nous n’avons aucun enregistrement qui l’explique et nous ne devinerons pas. Nous n’avons essayé qu’une configuration : PipeWire 1.6.12. Nous n’avons essayé ni PulseAudio seul, ni un PipeWire plus ancien, ni une autre distribution. Pour demander de l’aide, donnez la sortie de `lsusb -d 19f7:` et celle de `wpctl status`.' }
				]
			},
			{
				id: 'profile',
				title: '3. La carte est-elle sur un profil qui montre les voies ?',
				blocks: [
					{ p: 'La carte que nous avons enregistrée offre trois profils :' },
					{
						ul: [
							'`off` : la carte existe et rien ne joue ni n’enregistre.',
							'`HiFi`, nommé « RODECaster Pro II » : PipeWire liste 6 sorties et 11 entrées pour la console, nommées d’après ses voies. Les noms viennent du fichier de cas d’usage de la carte, dans la configuration ALSA du système.',
							'`pro-audio`, nommé « Pro Audio » : 2 sorties et 2 entrées. Nous n’avons pas enregistré leurs ports.'
						]
					},
					{ p: 'Choisissez le profil dans les réglages du son de votre bureau, ou dans l’onglet Configuration de `pavucontrol`. Dans un terminal, `pactl set-card-profile` fait la même chose : le nom de la carte ressemble à `alsa_card.usb-R__DE_RODECaster_Pro_II_SERIAL-00`, où SERIAL est le numéro de série de votre console. Nous ne l’avons pas essayé sur une carte laissée sur `off`.' },
					{ p: 'Si vous ne voyez qu’un périphérique stéréo « Analogique » ou « Numérique », votre système ne connaît peut-être pas encore le profil de la console : mettez d’abord le système à jour. Nous n’avons pas rencontré ce cas.' }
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
					{ p: 'où ID est le numéro que `wpctl status` affiche devant la sortie. Nous n’avons pas joué de son vers chacune des six sorties : les noms ci-dessus sont enregistrés, pas leur effet.' }
				]
			},
			{
				id: 'console',
				title: '5. La console laisse-t-elle passer le son ?',
				blocks: [
					{ p: 'Le son qui quitte l’ordinateur arrive sur une voie de la table de mixage de la console. Selon RØDE, une Pro II affecte par défaut la voie 7 à l’USB 1, la voie 8 à l’USB 1 Chat et la voie 9 à l’USB 2. Vérifiez sur l’écran de la console que la voie existe avec l’entrée USB, qu’elle n’est pas coupée, et que la sortie que vous écoutez (casque, enceintes) la reçoit.' },
					{ p: 'Une sortie peut porter le mixage principal (Main Mix), un mix-minus ou un mixage personnalisé (Custom). Le mix-minus est actif par défaut pour USB Chat, USB 2 et CallMe : la source concernée est retirée de ce qu’on lui renvoie. C’est le but d’un appel, et une raison pour laquelle une voie peut sembler muette.' },
					{ p: 'Cette étape dépend de la console plus que de Linux. Elle est la même sur n’importe quel ordinateur, et c’est ce qu’expliquent les guides de RØDE ([voies et sorties](https://rode.com/en-au/user-guides/rodecaster-pro-ii/setting-up-the-mixer-and-assigning-channels), en anglais).' }
				]
			},
			{
				id: 'other',
				title: 'Un autre problème : la console ne répond plus',
				blocks: [
					{ p: 'Si la console fonctionnait, puis que ses faders et ses boutons ont cessé de répondre après qu’un programme lui a parlé, c’est le blocage. Il a sa propre cause et son propre remède : [le blocage, et comment l’éviter](guide:linux#blocage).' }
				]
			},
			{
				id: 'sources',
				title: 'D’où viennent ces informations',
				blocks: [
					{
						ul: [
							'Les identifiants USB : les notes de protocole du projet (`docs/protocol/values.md`, « Models and USB ids »).',
							'Les noms, les profils et les voies : un enregistrement anonymisé du graphe PipeWire d’une Pro II (`pw-dump`), conservé comme fichier de test du projet (`crates/computer/tests/fixtures/dynamic.json`).',
							'Les réglages par défaut de la console : les guides d’utilisation de RØDE, lus par le projet en décembre 2026 ([voies et sorties](https://rode.com/en-au/user-guides/rodecaster-pro-ii/setting-up-the-mixer-and-assigning-channels), [connexions USB](https://rode.com/en-au/user-guides/rodecaster-pro-ii/a-guide-to-setting-up-usb-connections-on-the-rodecaster-pro-ii), [périphériques virtuels](https://rode.com/en-hr/user-guides/rodecaster-pro-ii/virtual-devices), tous en anglais).',
							'Linux : [l’article d’aide de RØDE sur Linux](https://help.rode.com/hc/en-us/articles/9028082796175-Are-R%C3%98DE-USB-Products-Supported-on-Linux-Computers), en anglais, qui dit que la reconnaissance et le fonctionnement ne sont pas garantis.'
						]
					}
				]
			}
		],
		questions: [
			['Ma RODECaster Pro 2 n’apparaît pas sous Linux. Par où commencer ?', 'Lancez `lsusb -d 19f7:`. S’il affiche la console, l’ordinateur la voit et le problème est dans le système audio ou sur la console. S’il n’affiche rien, regardez d’abord le câble, le port et l’ordinateur.'],
			['`lsusb` affiche 19f7:0026. Pourquoi rien ne marche comme prévu ?', 'C’est le port USB 2, une seconde carte son simple. Utilisez le port USB 1 pour le multipiste et pour les données de la console.'],
			['La console est listée mais je n’entends rien. Que faire ?', 'Choisissez « RODECaster Pro II System » comme sortie de votre système, puis vérifiez sur la console que la voie USB 1 est affectée, non coupée et envoyée vers la sortie que vous écoutez.'],
			['Quelles configurations avez-vous essayées ?', 'Une seule : PipeWire 1.6.12 avec une console au micrologiciel 1.7.7. Nous n’avons essayé ni PulseAudio seul, ni un PipeWire plus ancien, ni une autre distribution, ni les trois autres modes USB.'],
			['Est-ce le même problème que le blocage ?', 'Non. Le blocage est une console qui cesse de répondre après qu’un programme lui a parlé. Ici, l’ordinateur ne voit pas la console ou aucun son ne passe.']
		]
	},

	obs: {
		slug: 'rodecaster-obs-multipiste-pipewire',
		title: 'Enregistrer chaque fader sur sa piste dans OBS',
		seoTitle: 'Enregistrer chaque fader sur sa piste dans OBS',
		description: 'Enregistrer chaque fader d’une RODECaster Pro 2 sur sa piste dans OBS, sous Linux avec PipeWire : les dix entrées de la console et ce qui reste à essayer.',
		summary: 'Les dix entrées stéréo de la console dans PipeWire, quelle paire de voies est laquelle, et le côté OBS que nous n’avons pas encore essayé.',
		lead: `Sous Windows et macOS, le pilote de RØDE donne à OBS chaque fader de la ${COMPATIBLE} comme une entrée à part. Sous Linux aucun pilote n’est nécessaire : PipeWire liste déjà chaque fader comme une entrée stéréo. Cette page dit lesquelles, comment elles sont nommées et quelle paire de voies USB chacune utilise, d’après une console enregistrée. Nous n’avons pas encore lancé OBS dessus, et la partie OBS le dit.`,
		credit: `Écrit par Baptiste Gosselin, vérifié le 16 décembre 2026 sur une ${COMPATIBLE} au micrologiciel 1.7.7. Le graphe PipeWire utilisé ici a été enregistré avec PipeWire 1.6.12. La distribution et le noyau de cette machine n’ont pas été notés : cette page n’en nomme aucun.`,
		published: '2026-12-16',
		modified: '2026-12-16',
		sections: [
			{
				id: 'console',
				title: '1. Mettre la console en mode multipiste',
				blocks: [
					{ p: 'Activez le multipiste et choisissez l’entrée USB 1 étendue dans les réglages USB de la console (Outputs, Multitrack, USB, d’après le guide de RØDE). La console revient sur le bus USB avec un autre identifiant. Vérifiez-le :' },
					{ code: 'lsusb -d 19f7:' },
					{ p: 'Vous voulez `19f7:0094` : multipiste actif, avant ou après le fader, avec l’entrée étendue. C’est le mode de notre enregistrement. Nous n’avons pas comparé ce qu’enregistrent l’avant-fader et l’après-fader. Les trois autres modes (`0037`, `0092`, `0078`) ne sont pas enregistrés de notre côté : leurs périphériques peuvent porter d’autres noms.' },
					{ p: 'RØDE documente un flux multipiste de 16 voies pour ses pilotes sous Windows et macOS : le mixage, les quatre entrées XLR ou TRS, le Bluetooth, les pads, puis USB Main, USB Chat et USB Secondary. Depuis le micrologiciel 1.7.3, les notes de version de RØDE disent que le multipiste suit la disposition de la table de mixage. Ce que PipeWire montre ci-dessous est ce que nous avons enregistré au micrologiciel 1.7.7. Ce n’est pas la disposition à 16 voies.' }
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
					{ p: 'Les noms et les paires sont enregistrés. Nous n’avons pas vérifié, avec un signal sur chaque fader tour à tour, que chaque paire porte la voie du fader du même nom. Les noms viennent de la configuration de la carte.' }
				]
			},
			{
				id: 'obs',
				title: '3. Dans OBS : un plan, pas encore essayé',
				blocks: [
					{ note: 'Nous n’avons pas lancé OBS sur cette console sous Linux, ni en version native ni en Flatpak. Tout ce qui précède est enregistré, le plan ci-dessous n’est pas testé.' },
					{
						ol: [
							'Dans OBS, ajoutez une source de capture audio pour chaque fader voulu, en prenant son entrée dans PipeWire, et choisissez l’entrée par son nom : « RODECaster Pro II Fader 1 », et ainsi de suite.',
							'Dans les réglages audio d’OBS, donnez à chaque source sa propre piste, et enregistrez toutes ces pistes. La documentation d’OBS explique comment.',
							'Réglez OBS sur 48 kHz, la fréquence que la fiche technique de RØDE donne pour la console (24 bits).',
							'Enregistrez quelques secondes avec un signal sur un seul fader à la fois, et vérifiez que chaque piste ne porte que ce fader.'
						]
					},
					{ p: 'La page de RØDE sur OBS et le multipiste est écrite pour la Duo avec son pilote sous Windows et macOS : [How to use your RØDECaster Pro II Duo with OBS Multitrack](https://help.rode.com/hc/en-us/articles/6798161158671) (en anglais).' }
				]
			},
			{
				id: 'untried',
				title: 'Ce que nous n’avons pas essayé',
				blocks: [
					{
						ul: [
							'OBS lui-même, en version native ou en Flatpak, et tout autre enregistreur (Ardour, Audacity, Reaper).',
							'Les trois autres modes USB, et la différence entre avant-fader et après-fader.',
							'Un signal sur chaque paire de voies, un fader après l’autre.',
							'Un autre PipeWire que 1.6.12, PulseAudio seul, et toute autre distribution.'
						]
					},
					{ p: 'Enregistrer du son ne provoque pas le blocage de la console, d’après nos essais. Les programmes qui parlent à son interface de commande, si : [comment l’éviter](guide:linux#blocage). Si les entrées ci-dessus n’apparaissent pas, commencez par [la console absente ou muette](guide:detect).' }
				]
			},
			{
				id: 'sources',
				title: 'D’où viennent ces informations',
				blocks: [
					{
						ul: [
							'Les noms, le profil et les paires de voies : un enregistrement anonymisé du graphe PipeWire d’une Pro II (`pw-dump`), conservé comme fichier de test du projet (`crates/computer/tests/fixtures/dynamic.json`). Il a été enregistré dans le mode `19f7:0094` avec PipeWire 1.6.12.',
							'Les identifiants USB et les modes multipiste : les notes de protocole du projet (`docs/protocol/values.md`).',
							'RØDE : le [guide des connexions USB](https://rode.com/en-au/user-guides/rodecaster-pro-ii/a-guide-to-setting-up-usb-connections-on-the-rodecaster-pro-ii), les [notes de version du micrologiciel](https://update.rode.com/notes/rcp2/) et la fiche technique de la console, tous en anglais.'
						]
					}
				]
			}
		],
		questions: [
			['Puis-je enregistrer chaque fader d’une RODECaster Pro 2 sur sa piste dans OBS sous Linux ?', 'PipeWire liste chaque fader comme une entrée stéréo à part : OBS a ce qu’il faut pour les prendre une par une. Nous avons enregistré ces entrées sur une console. Nous n’avons pas encore lancé OBS dessus.'],
			['Faut-il le pilote de périphériques virtuels de RØDE sous Linux ?', 'Non. Le pilote est pour Windows et macOS. Sous Linux les entrées sont des voies USB ordinaires que PipeWire liste tout seul.'],
			['Pourquoi ne vois-je pas dix entrées ?', 'Vérifiez que `lsusb -d 19f7:` affiche `19f7:0094`, c’est-à-dire multipiste actif avec l’entrée étendue, et que la carte est sur son profil `HiFi` : [les vérifications](guide:detect). Les autres modes ne sont pas enregistrés de notre côté.'],
			['Quelle entrée porte tout le mixage ?', '« RODECaster Pro II Main », la sortie Main de la console, sur les voies USB 1 et 2.']
		]
	}

};

export const GUIDES: GuidesBundle = { words: WORDS, library: LIBRARY, indexTitle: 'Guides : la RØDECaster Pro II sur l’ordinateur' };
