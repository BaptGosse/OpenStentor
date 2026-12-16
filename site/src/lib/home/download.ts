import { COMPATIBLE, NAME, SLUG } from '#lib/brand.ts';
import type { Family, Processor, System } from '#lib/downloads.ts';
import type { Lang } from './copy.ts';

export interface DownloadCopy {
	button: { plain: string; soon: string; file(name: string): string };
	title: string;
	text: string;
	soonText: string;
	/** Said instead of it while the source repository is private. */
	soonPrivate: string;
	unknownText: string;
	system: string;
	family: string;
	processor: string;
	systems: Record<System, string>;
	families: Record<Family, string>;
	processors: Record<Processor, string>;
	preparing(name: string): string;
	mac: string;
	arch: string;
	source: string;
	sourceText: string;
	checksum: string;
	copy: string;
	copied: string;
	next: string;
	steps: { title: string; text: string; code?: string }[];
	guide: string;
	every: string;
	needsScript: string;
	compatible: { title: string; rows: [string, string][]; state: string; features: string; tests: string };
}

const PROTECT = `sudo /usr/libexec/${SLUG}/${SLUG}-protect apply`;

export const DOWNLOAD: Record<Lang, DownloadCopy> = {
	en: {
		button: { plain: 'Download', soon: 'Coming soon', file: (name) => `Download for ${name}` },
		title: 'One file, and it is yours.',
		text: 'No account, nothing to sign up for. Everything stays on your computer.',
		soonText: `The first packages are being prepared. Until then, ${NAME} builds from its source in a few minutes.`,
		soonPrivate: 'The first packages are being prepared. The source code will be published with the first version.',
		unknownText: 'GitHub did not answer when this page was made, so the files cannot be listed here.',
		system: 'System',
		family: 'Distribution',
		processor: 'Processor',
		systems: { linux: 'Linux', windows: 'Windows', macos: 'macOS' },
		families: { fedora: 'Fedora', debian: 'Debian, Ubuntu', arch: 'Arch', other: 'Another one' },
		processors: { 'x86-64': 'Intel or AMD, 64-bit', arm64: 'ARM, 64-bit', armv7: 'ARM, 32-bit', riscv64: 'RISC-V', x86: 'Intel or AMD, 32-bit' },
		preparing: (name) => `The file for ${name} is in preparation.`,
		mac: 'One application for Apple silicon and Intel.',
		arch: 'On Arch, build the package from the recipe in the repository.',
		source: 'Build it from source',
		sourceText: 'You need Rust 1.92 or later. Add --demo to try it without a console.',
		checksum: 'Checksum',
		copy: 'Copy',
		copied: 'Copied',
		next: 'Then, two things',
		steps: [
			{ title: 'Protect the console', text: 'Without this setting, the console freezes when a program stops listening to it. Run this once, then restart the computer.', code: PROTECT },
			{ title: 'Plug it in', text: `Connect the USB 1 port of the console to the computer and open ${NAME}. It finds the console by itself.` }
		],
		guide: 'Installation guide',
		every: 'Every file',
		needsScript: 'All the files are on the downloads page.',
		compatible: {
			title: 'What it works with',
			rows: [
				['Console', `${COMPATIBLE}, studied on firmware 1.7.7. The Duo has not been tried.`],
				['Linux', 'Intel, AMD and ARM, 64-bit. 32-bit and RISC-V are in preparation.'],
				['Windows and macOS', 'In preparation.'],
				['Applications on faders', 'Linux with PipeWire.'],
				['Firmware updates', 'Still done on the console, or with the official application.']
			],
			state: `${NAME} is young, and some settings have only been tried on a simulated console. The list of features says which, one by one.`,
			features: 'List of features',
			tests: 'Test results'
		}
	},
	fr: {
		button: { plain: 'Télécharger', soon: 'Bientôt disponible', file: (name) => `Télécharger pour ${name}` },
		title: 'Un fichier, et c’est parti.',
		text: 'Pas de compte, pas d’inscription. Tout reste sur votre ordinateur.',
		soonText: `Les premiers paquets sont en préparation. D’ici là, ${NAME} se compile depuis son code source en quelques minutes.`,
		soonPrivate: 'Les premiers paquets sont en préparation. Le code source sera publié avec la première version.',
		unknownText: 'GitHub n’a pas répondu quand cette page a été produite : les fichiers ne peuvent pas être listés ici.',
		system: 'Système',
		family: 'Distribution',
		processor: 'Processeur',
		systems: { linux: 'Linux', windows: 'Windows', macos: 'macOS' },
		families: { fedora: 'Fedora', debian: 'Debian, Ubuntu', arch: 'Arch', other: 'Une autre' },
		processors: { 'x86-64': 'Intel ou AMD, 64 bits', arm64: 'ARM, 64 bits', armv7: 'ARM, 32 bits', riscv64: 'RISC-V', x86: 'Intel ou AMD, 32 bits' },
		preparing: (name) => `Le fichier pour ${name} est en préparation.`,
		mac: 'Une seule application pour les puces Apple et Intel.',
		arch: 'Sur Arch, construisez le paquet avec la recette du dépôt.',
		source: 'Compiler le code source',
		sourceText: 'Il faut Rust 1.92 ou plus récent. Ajoutez --demo pour l’essayer sans console.',
		checksum: 'Somme de contrôle',
		copy: 'Copier',
		copied: 'Copié',
		next: 'Ensuite, deux gestes',
		steps: [
			{ title: 'Protégez la console', text: 'Sans ce réglage, elle se fige dès qu’un programme cesse de l’écouter. Lancez cette commande une fois, puis redémarrez l’ordinateur.', code: PROTECT },
			{ title: 'Branchez-la', text: `Reliez le port USB 1 de la console à l’ordinateur et ouvrez ${NAME}. Il la trouve tout seul.` }
		],
		guide: 'Guide d’installation (en anglais)',
		every: 'Tous les fichiers (en anglais)',
		needsScript: 'Tous les fichiers sont sur la page des téléchargements (en anglais).',
		compatible: {
			title: 'Ce qui fonctionne avec',
			rows: [
				['Console', `${COMPATIBLE}, étudiée avec le firmware 1.7.7. La Duo n’a pas été essayée.`],
				['Linux', 'Intel, AMD et ARM en 64 bits. Le 32 bits et RISC-V sont en préparation.'],
				['Windows et macOS', 'En préparation.'],
				['Applications sur les faders', 'Linux avec PipeWire.'],
				['Mises à jour du firmware', 'Toujours depuis la console ou avec l’application officielle.']
			],
			state: `${NAME} est jeune, et certains réglages n’ont été essayés que sur une console simulée. La liste des fonctions le précise, une par une.`,
			features: 'Liste des fonctions (en anglais)',
			tests: 'Résultats des tests (en anglais)'
		}
	}
};
