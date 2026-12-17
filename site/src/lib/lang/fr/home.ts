import { COMPATIBLE, NAME } from '#lib/brand.ts';
import type { DownloadCopy, HomeCopy } from '../types.ts';


export const COPY: HomeCopy = {
	title: `${NAME} : logiciel libre pour la ${COMPATIBLE}`,
	description: `Application libre et gratuite pour piloter la ${COMPATIBLE} sous Linux : faders, mixages, pads, enregistrements, shows. Windows et macOS : en essai.`,
	note: 'Projet indépendant, non affilié à RØDE.',
	pictured: `${COMPATIBLE}, de RØDE`,
	plain: `${NAME} est une application libre et gratuite pour contrôler votre ${COMPATIBLE}.`,
	console: 'Console simulée',
	screen: `La page d’une voie dans ${NAME} : un grand bouton de gain réglé sur 39 dB, entouré du niveau de la voix, puis la source, le micro et le préréglage de la voix.`,
	film: { skip: 'Passer l’animation', again: 'Revoir le film' },
	controls: { record: 'Enregistrer', fader: 'Fader {number}', pad: 'Pad {number}, {name}' },
	scenes: {
		opening: { above: 'Le logiciel libre pour votre console', title: 'Ça va\ns’entendre.', text: '' },
		voice: {
			above: 'Micros',
			title: 'Haut la voix.',
			text: `Choisissez votre micro, parlez : ${NAME} vous dit où placer le gain. L’alimentation fantôme, les filtres et le compresseur sont juste à côté, avec les mots de la console.`
		},
		faders: {
			above: 'Faders',
			title: 'Au doigt et à l’œil.',
			text: 'Poussez un fader sur la console, il bouge à l’écran. Poussez-le à l’écran, le son suit. Les neuf voies sont là, même les trois que la main n’atteint pas.'
		},
		mixes: {
			above: 'Mixages',
			title: 'À chacun son son.',
			text: 'Quatre casques, les enceintes, le direct, l’appel en cours : chaque sortie a son propre mélange. Retirez votre invité de ce qu’il entend, et son écho disparaît.'
		},
		pads: {
			above: 'Soixante-quatre pads',
			title: 'Tapez dans le mille.',
			text: `Donnez un fichier à un pad, coupez ce qui dépasse, choisissez sa couleur et ce que fait l’appui. Le format importe peu : ${NAME} le convertit pour la console.`
		},
		record: {
			above: 'Enregistrement',
			title: 'C’est dans la boîte.',
			text: 'Lancez l’enregistrement d’un côté ou de l’autre, puis rapatriez vos prises sur l’ordinateur. La carte reste à sa place.'
		},
		app: {
			above: 'L’application',
			title: 'Voyez plus grand.',
			text: 'Chaque voie a sa page, et le gain y tient la première place. Simple le premier jour ; un clic ouvre l’égaliseur et tout le reste quand l’envie vous prend.'
		},
		setup: {
			above: 'Shows',
			title: 'Comme si de rien n’était.',
			text: 'Toute la console tient dans un fichier. Essayez tout, changez tout, puis retrouvez-la telle quelle. Les mots de passe n’y figurent que si vous le demandez.'
		},
		apps: {
			above: 'Son de l’ordinateur',
			title: 'Baissez le jeu, pas les copains.',
			text: `Sous Linux, ${NAME} envoie chaque application sur le fader de votre choix : la musique sur l’un, le jeu sur un autre, la discussion sur un troisième.`
		},
		download: { above: '', title: 'À vous le son.', text: '' }
	},
	channels: ['Voix', 'Invité', 'Web', 'Discussion', 'Jeu', 'Musique']
};

export const DOWNLOAD: DownloadCopy = {
	button: { plain: 'Télécharger', soon: 'Bientôt disponible', file: 'Télécharger pour {name}' },
	title: 'Un fichier, et c’est parti.',
	text: 'Pas de compte, pas d’inscription. Tout reste sur votre ordinateur.',
	soonText: `Les premiers paquets sont en préparation. D’ici là, ${NAME} se compile depuis son code source.`,
	soonPrivate: 'Les premiers paquets sont en préparation. Le code source sera publié avec la première version.',
	unknownText: 'GitHub n’a pas répondu quand cette page a été produite : les fichiers ne peuvent pas être listés ici.',
	beta: 'C’est une version bêta : peu de choses ont été confirmées sur une vraie console. Ne l’utilisez pas pour la première fois pendant une émission en direct, et sauvegardez d’abord vos réglages.',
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
	needsFrom: 'Demande une version basée sur {base} {from} ou plus récente.',
	install: { title: 'Installer le fichier', text: 'Lancez ceci dans le dossier où vous avez enregistré le fichier. Il installe le fichier et ce dont il a besoin, mais ne se met pas à jour tout seul.' },
	nix: { title: 'Avec Nix', text: 'Il n’y a pas de fichier à télécharger : Nix construit le programme à partir des sources du projet. Le guide montre le module NixOS, qui installe aussi la règle d’accès et la protection contre le gel.' },
	more: 'Autres fichiers pour cette machine :',
	processors: { 'x86-64': 'Intel ou AMD, 64 bits', arm64: 'ARM, 64 bits', armv7: 'ARM, 32 bits', riscv64: 'RISC-V', x86: 'Intel ou AMD, 32 bits' },
	preparing: 'Le fichier pour {name} est en préparation.',
	repository: { title: 'Avec votre gestionnaire de paquets', text: `La façon conseillée. Ces commandes ajoutent le dépôt signé d’${NAME} et installent la version déjà compilée. Les nouvelles versions arrivent ensuite avec les mises à jour de votre système.` },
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
	next: 'Ensuite, deux gestes',
	steps: [
		{ title: 'Protégez la console', text: 'Les paquets rpm, deb et Arch installent une petite garde qui évite que la console se fige quand un programme cesse de l’écouter : rien à régler. L’AppImage ne le peut pas : lisez le guide d’installation.' },
		{ title: 'Branchez-la', text: `Reliez le port USB 1 de la console à l’ordinateur et ouvrez ${NAME}. Il la trouve tout seul.` }
	],
	guide: 'Guide d’installation',
	every: 'Tous les fichiers',
	needsScript: 'Tous les fichiers sont sur la page des téléchargements.',
	compatible: {
		title: 'Ce qui fonctionne avec',
		rows: [
			['Console', `${COMPATIBLE}, étudiée avec le firmware 1.7.7. La Duo n’a pas été essayée.`],
			['Linux', 'Intel et AMD, 64 bits, essayé avec une console. ARM, 32 bits et RISC-V : jamais essayés.'],
			['Windows et macOS', 'Ouvert sur des machines d’essai, jamais avec une console.'],
			['BSD', 'Essayé dans une machine virtuelle, sans console.'],
			['Applications sur les faders', 'Linux avec PipeWire.'],
			['Mises à jour du firmware', 'Toujours depuis la console ou avec l’application officielle.']
		],
		state: `${NAME} est jeune, et certains réglages n’ont été essayés que sur une console simulée. La liste des fonctions le précise, une par une.`,
		features: 'Liste des fonctions',
		tests: 'Résultats des tests'
	}
};
