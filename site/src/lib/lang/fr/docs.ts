import { COMPATIBLE, NAME } from '#lib/brand.ts';
import type { DocsCopy } from '../types.ts';

export const DOCS: DocsCopy = {
	title: `Aide ${NAME} : guides, installation et automatisation`,
	description: `Guides pour la ${COMPATIBLE} sous Linux, installation et utilisation de ${NAME}, systèmes pris en charge et automatisation par scripts.`,
	heading: 'Aide',
	guides: 'Guides',
	using: 'Installer et utiliser',
	pages: {
		install: {
			description: `Installer ${NAME} sous Linux : paquet pour Fedora, Debian ou Arch, AppImage, Flatpak ou Nix, puis le réglage qui évite le blocage de la console.`,
			summary: 'Paquets, dépôts et fichiers pour chaque système, accès à la console et protection contre le blocage.'
		},
		automation: {
			description: `Piloter la ${COMPATIBLE} par script avec ${NAME} : ligne de commande, socket local, WebSocket, OSC et MIDI, avec exemples pour OBS et Stream Deck.`,
			summary: 'Ligne de commande, socket local, WebSocket, OSC et MIDI, avec des exemples pour le shell, Python, OBS et Stream Deck.'
		},
		platforms: {
			description: `Systèmes et processeurs pour lesquels ${NAME} est compilé, ce qui change sous Linux, Windows, macOS et BSD, et ce qui a été essayé sur une vraie console.`,
			summary: 'Les systèmes et processeurs pris en charge, ce qui change de l’un à l’autre, et ce qui a été essayé sur une vraie console.'
		}
	},
	search: 'Rechercher dans l’aide',
	navigation: 'Aide',
	onThisPage: 'Sur cette page',
	table: 'Tableau',
	soon: `${NAME} n’est pas encore sorti. Cette page est écrite pour sa première version : les fichiers, les commandes et les dépôts qu’elle nomme ne fonctionnent pas avant.`,
	repository: '{file}, dans le dépôt',
	results: {
		title: 'Recherche',
		found: { one: '{count} section pour « {query} »', other: '{count} sections pour « {query} »' },
		none: 'Aucune section ne contient « {query} ».',
		failed: 'L’index de recherche n’a pas pu être chargé. Saisissez de nouveau pour réessayer.',
		in: 'dans {page}'
	}
};
