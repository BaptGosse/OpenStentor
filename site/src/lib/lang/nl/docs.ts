import { COMPATIBLE, NAME } from '#lib/brand.ts';
import type { DocsCopy } from '../types.ts';

export const DOCS: DocsCopy = {
	title: `Help voor ${NAME}: handleidingen, installatie en automatisering`,
	description: `Handleidingen voor de ${COMPATIBLE} op Linux, ${NAME} installeren en gebruiken, ondersteunde systemen en automatiseren met scripts.`,
	heading: 'Help',
	guides: 'Handleidingen',
	using: 'Installeren en gebruiken',
	pages: {
		install: {
			description: `${NAME} installeren op Linux: pakket voor Fedora, Debian of Arch, AppImage, Flatpak of Nix, en de instelling tegen het vastlopen van de console.`,
			summary: 'De pakketten en repositories voor elk systeem, toegang tot de console en de bescherming tegen vastlopen.'
		},
		automation: {
			description: `De ${COMPATIBLE} bedienen met scripts via ${NAME}: opdrachtregel, socket, WebSocket, OSC en MIDI. Voorbeelden voor shell, Python, OBS en Stream Deck.`,
			summary: 'Opdrachtregel, lokale socket, WebSocket, OSC en MIDI, met voorbeelden voor de shell, Python, OBS en Stream Deck.'
		},
		platforms: {
			description: `Voor welke systemen en processoren ${NAME} wordt gebouwd, wat er verschilt op Linux, Windows, macOS en BSD en wat op een echte console is geprobeerd.`,
			summary: 'De systemen en processoren waarvoor het is gebouwd, wat ze onderscheidt en wat op een echte console is geprobeerd.'
		}
	},
	search: 'Zoeken in de help',
	navigation: 'Help',
	onThisPage: 'Op deze pagina',
	table: 'Tabel',
	soon: `${NAME} is nog niet uit. De bestanden, opdrachten en repositories die op deze pagina staan, werken pas met de eerste versie.`,
	repository: '{file} in de repository',
	results: {
		title: 'Zoeken',
		found: { one: '{count} onderdeel voor ‘{query}’', other: '{count} onderdelen voor ‘{query}’' },
		none: 'Niets bevat ‘{query}’.',
		failed: 'De zoekindex kon niet worden geladen. Typ opnieuw om het nog eens te proberen.',
		in: 'in {page}'
	}
};
