import { COMPATIBLE, NAME } from '#lib/brand.ts';
import type { DocsCopy } from '../types.ts';

export const DOCS: DocsCopy = {
	title: `Help voor ${NAME}: handleidingen, installatie en automatisering`,
	description: `Handleidingen voor de ${COMPATIBLE} op Linux, hoe je ${NAME} installeert en gebruikt, op welke systemen het draait en hoe je het met scripts automatiseert.`,
	heading: 'Help',
	guides: 'Handleidingen',
	using: 'Installeren en gebruiken',
	pages: {
		install: {
			description: `${NAME} installeren op Linux: het pakket voor Fedora, Debian of Arch, een AppImage, Flatpak of Nix, en daarna de instelling die voorkomt dat de console vastloopt.`,
			summary: 'Pakketten, repositories en bestanden voor elk systeem, toegang tot de console en de bescherming tegen vastlopen.'
		},
		automation: {
			description: `De ${COMPATIBLE} met scripts bedienen via ${NAME}: opdrachtregel, lokale socket, WebSocket, OSC en MIDI, met voorbeelden voor de shell, Python, OBS en Stream Deck.`,
			summary: 'Opdrachtregel, lokale socket, WebSocket, OSC en MIDI, met voorbeelden voor de shell, Python, OBS en Stream Deck.'
		},
		platforms: {
			description: `Voor welke systemen en processoren ${NAME} wordt gebouwd, wat er verschilt op Linux, Windows, macOS en BSD en wat tot nu toe met een echte console is geprobeerd.`,
			summary: 'De systemen en processoren waarvoor het is gebouwd, wat ze onderscheidt en wat op een echte console is geprobeerd.'
		}
	},
	search: 'Zoeken in de help',
	navigation: 'Help',
	onThisPage: 'Op deze pagina',
	table: 'Tabel',
	soon: `${NAME} is nog niet uit. Deze pagina is geschreven voor de eerste versie: de bestanden, opdrachten en repositories die erin staan, werken daarvoor niet.`,
	repository: '{file} in de repository',
	results: {
		title: 'Zoeken',
		found: { one: '{count} onderdeel voor ‘{query}’', other: '{count} onderdelen voor ‘{query}’' },
		none: 'Niets bevat ‘{query}’.',
		failed: 'De zoekindex kon niet worden geladen. Typ opnieuw om het nog eens te proberen.',
		in: 'in {page}'
	}
};
