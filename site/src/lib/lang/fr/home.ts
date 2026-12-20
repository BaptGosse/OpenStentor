import { COMPATIBLE, NAME } from '#lib/brand.ts';
import type { DownloadCopy, HomeCopy } from '../types.ts';


export const COPY: HomeCopy = {
	title: `${NAME} : logiciel libre pour la ${COMPATIBLE}`,
	description: `Application libre et gratuite pour régler la ${COMPATIBLE} depuis Linux : micros, faders, mixages, pads, enregistrements. Windows et macOS en essai.`,
	note: 'Projet indépendant, non affilié à RØDE.',
	pictured: `${COMPATIBLE}, de RØDE`,
	plain: `${NAME} est une application libre et gratuite pour contrôler votre ${COMPATIBLE}.`,
	console: 'Console simulée',
	screen: `La page d’une voie dans ${NAME} : un grand bouton de gain réglé sur 39 dB, entouré du niveau de la voix, puis la source, le micro et le préréglage de la voix.`,
	film: { skip: 'Passer l’animation', again: 'Revoir le film' },
	controls: { record: 'Enregistrer', fader: 'Fader {number}', pad: 'Pad {number}, {name}' },
	scenes: {
		opening: { title: 'Ça va\ns’entendre.', text: `Une application libre pour la ${COMPATIBLE}` },
		voice: {
			title: 'Réglez votre micro',
			text: `Choisissez le modèle de votre micro et parlez : ${NAME} vous propose un gain. Le 48 V, les filtres et le compresseur sont sur la même page, avec les mêmes noms que sur la console.`
		},
		faders: {
			title: 'Réglez les faders d’un côté ou de l’autre',
			text: 'Bougez un fader sur la console, il bouge à l’écran. Bougez-le à l’écran, le son suit. Les trois faders virtuels sont affichés à côté des six vrais.'
		},
		mixes: {
			title: 'Choisissez ce que chacun entend',
			text: 'Casques, enceintes, direct, appels : chaque sortie a son mixage. Si un invité s’entend en écho, enlevez-le de son propre retour.'
		},
		pads: {
			title: '64 pads à remplir',
			text: `Choisissez un fichier sur l’ordinateur, coupez-le, donnez une couleur au pad. MP3, FLAC ou autre, ${NAME} le convertit pour la console.`
		},
		obs: {
			title: 'Pilotez OBS depuis la console',
			text: 'Un pad met une scène à l’antenne et reste allumé tant qu’on la voit. Un autre lance le direct ou l’enregistrement, et un fader règle le volume d’une source d’OBS.'
		},
		everywhere: {
			title: 'Envoyez le son de la console partout',
			text: 'Vers une radio en ligne ou tous les appareils de la maison, avec le mixage de la console ou le vôtre.'
		},
		guests: {
			title: 'Faites entrer un invité avec un lien',
			text: 'Il l’ouvre dans son navigateur, sans compte ni installation, et sa voix arrive sur un fader. La régie, elle, vous répond par l’interphone.'
		},
		record: {
			title: 'Récupérez vos enregistrements sans sortir la carte',
			text: 'Lancez l’enregistrement depuis l’ordinateur ou depuis la console, puis copiez les fichiers par le câble USB.'
		},
		app: {
			title: 'Une page par voie',
			text: 'En mode simple : le gain, le micro et un préréglage. En mode avancé : l’égaliseur, le compresseur et tout le reste.'
		},
		setup: {
			title: 'Gardez toute la\u00a0console dans un fichier',
			text: 'Voies, mixages, pads : enregistrez un réglage qui vous plaît pour le comparer ou le rappeler plus tard. Les mots de passe n’y sont pas, sauf si vous le demandez.'
		},
		apps: {
			title: 'Baissez le jeu, pas les copains.',
			text: 'Sous Linux, chaque application peut aller sur son propre fader : la musique d’un côté, Discord de l’autre.'
		},
		download: { title: `Télécharger ${NAME}`, text: '' }
	},
	obs: { scenes: ['Caméra', 'Jeu', 'Écran', 'Pause'], live: 'À l’antenne' },
	everywhere: {
		places: [
			['Radio en ligne', 'Icecast, SHOUTcast, AzuraCast'],
			['Réseau local', 'VLC, VBAN, RTSP, NDI®'],
			['Téléphone', 'un lien à ouvrir dans le navigateur'],
			['OBS', 'chaque voie sur sa piste, avec son nom']
		],
		notice: 'NDI® est une marque déposée de Vizrt NDI AB.',
		guides: 'Les guides pas à pas'
	},
	channels: ['Voix', 'Invité', 'Web', 'Discussion', 'Jeu', 'Musique']
};

export const DOWNLOAD: DownloadCopy = {
	button: { plain: 'Télécharger', soon: 'Bientôt disponible', file: 'Télécharger pour {name}' },
	title: 'Le fichier pour votre système',
	text: 'Il n’y a pas de compte à créer, et vos réglages restent sur votre ordinateur.',
	soonText: `Les premiers paquets sont en préparation. En attendant, vous pouvez compiler ${NAME} depuis son code source.`,
	soonPrivate: 'Les premiers paquets sont en préparation. Le code source sera publié avec la première version.',
	unknownText: 'GitHub n’a pas répondu au moment où cette page a été produite : la liste des fichiers manque.',
	beta: 'C’est une version bêta, encore peu essayée sur une vraie console. Ne la lancez pas pour la première fois en plein direct, et sauvegardez d’abord vos réglages.',
	betaShort: 'Version bêta',
	system: 'Système',
	family: 'Distribution',
	bsd: 'Quel BSD',
	processor: 'Processeur',
	systems: { linux: 'Linux', windows: 'Windows', macos: 'macOS', bsd: 'BSD' },
	families: { debian: 'Debian, Ubuntu', fedora: 'Fedora', rhel: 'RHEL, AlmaLinux, Rocky', suse: 'openSUSE', arch: 'Arch', alpine: 'Alpine, postmarketOS', void: 'Void', slackware: 'Slackware', nix: 'NixOS, Nix', other: 'Une autre' },
	bsds: { freebsd14: 'FreeBSD 14', freebsd15: 'FreeBSD 15', openbsd: 'OpenBSD', netbsd: 'NetBSD', dragonfly: 'DragonFly BSD' },
	distribution: 'Votre distribution',
	distributionHint: 'Tapez son nom, par exemple Ubuntu ou Bazzite',
	needsFrom: 'Version minimale : {base} {from}.',
	install: { title: 'Installer le fichier', text: 'Lancez ceci dans le dossier où vous avez enregistré le fichier. Il installe le fichier et ce dont il a besoin, mais ne se met pas à jour tout seul.' },
	nix: { title: 'Avec Nix', text: 'Il n’y a pas de fichier à télécharger : Nix construit le programme à partir des sources du projet. Le guide montre le module NixOS, qui installe aussi la règle d’accès et la protection contre le gel.' },
	more: 'Autres fichiers pour cette machine :',
	processors: { 'x86-64': 'Intel ou AMD, 64 bits', arm64: 'ARM, 64 bits', armv7: 'ARM, 32 bits', riscv64: 'RISC-V', x86: 'Intel ou AMD, 32 bits' },
	preparing: 'Le fichier pour {name} est en préparation.',
	repository: { title: 'Avec votre gestionnaire de paquets', text: `C’est la façon conseillée. Ces commandes ajoutent le dépôt signé de packages.baptgosse.eu, qui sert aussi d’autres programmes, et installent la version déjà compilée. Les mises à jour arrivent ensuite avec celles de votre système.` },
	setup: 'Un seul fichier pour tous les processeurs',
	portable: { exe: 'Programme portable', exeText: 'Un seul fichier pour une clé USB ou un ordinateur où l’installation est interdite. Il garde ses réglages à côté de lui.', zip: 'Archive compressée', zipText: 'Rien à installer non plus, et elle contient aussi le programme en ligne de commande (bin\\openstentor.exe).' },
	store: 'L’obtenir sur le Microsoft Store',
	mac: 'Une seule application pour les puces Apple et Intel.',
	bsdNote: 'Essayé dans une machine virtuelle, sans console. Seul FreeBSD peut joindre une console, par hidraw ; les autres systèmes ouvrent l’interface avec la console simulée.',
	arch: 'Sur Arch, construisez le paquet avec la recette du dépôt.',
	source: 'Compiler le code source',
	sourceText: 'Il faut Rust 1.92 ou plus récent. Ajoutez --demo pour l’essayer sans console.',
	checksum: 'Somme de contrôle',
	copy: 'Copier',
	copied: 'Copié',
	next: 'Une fois installé',
	steps: [
		{ title: 'Protégez la console', text: 'La console peut se figer quand un programme cesse de l’écouter. Les paquets rpm, deb et Arch installent une petite garde qui l’évite, et vous n’avez rien à régler. L’AppImage ne peut pas l’installer : dans ce cas, suivez le guide d’installation.' },
		{ title: 'Branchez la console', text: `Reliez son port USB 1 à l’ordinateur et ouvrez ${NAME}, qui la trouve tout seul.` }
	],
	guide: 'Guide d’installation',
	every: 'Tous les fichiers',
	needsScript: 'Tous les fichiers sont sur la page des téléchargements.',
	compatible: {
		title: 'Compatibilité',
		rows: [
			['Console', `${COMPATIBLE}, étudiée avec le firmware 1.7.7. La Duo n’a pas été essayée.`],
			['Linux', 'Intel et AMD, 64 bits, essayé avec une console. ARM, 32 bits et RISC-V : jamais essayés.'],
			['Windows et macOS', 'Ouvert sur des machines d’essai, jamais avec une console.'],
			['BSD', 'Essayé dans une machine virtuelle, sans console.'],
			['Applications sur les faders', 'Linux avec PipeWire.'],
			['Mises à jour du firmware', 'Toujours depuis la console ou avec l’application officielle.']
		],
		state: `${NAME} est encore jeune, et une partie des réglages n’a été essayée que sur une console simulée. La liste des fonctions dit lesquels.`,
		features: 'Liste des fonctions',
		tests: 'Résultats des tests'
	}
};
