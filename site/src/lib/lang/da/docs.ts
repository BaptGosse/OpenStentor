import { COMPATIBLE, NAME } from '#lib/brand.ts';
import type { DocsCopy } from '../types.ts';

export const DOCS: DocsCopy = {
	title: `Hjælp til ${NAME}: guides, installation og automatisering`,
	description: `Guides til ${COMPATIBLE} på Linux, sådan installerer og bruger du ${NAME}, hvilke systemer det kører på, og hvordan du automatiserer det med scripts.`,
	heading: 'Hjælp',
	guides: 'Guides',
	using: 'Installer og brug',
	pages: {
		install: {
			description: `Installer ${NAME} på Linux: pakken til Fedora, Debian eller Arch, en AppImage, Flatpak eller Nix, og så indstillingen, der forhindrer, at konsollen fryser.`,
			summary: 'Pakker, arkiver og filer til hvert system, adgang til konsollen og beskyttelsen mod frysning.'
		},
		automation: {
			description: `Styr ${COMPATIBLE} med scripts via ${NAME}: kommandolinje, lokal socket, WebSocket, OSC og MIDI, med eksempler til shell, Python, OBS og Stream Deck.`,
			summary: 'Kommandolinje, lokal socket, WebSocket, OSC og MIDI, med eksempler til shell, Python, OBS og Stream Deck.'
		},
		platforms: {
			description: `Hvilke systemer og processorer ${NAME} bygges til, hvad der er anderledes på Linux, Windows, macOS og BSD, og hvad der er prøvet med en rigtig konsol indtil nu.`,
			summary: 'De systemer og processorer, det bygges til, hvad der adskiller dem, og hvad der er prøvet på en rigtig konsol.'
		}
	},
	search: 'Søg i hjælpen',
	navigation: 'Hjælp',
	onThisPage: 'På denne side',
	table: 'Tabel',
	soon: `${NAME} er ikke udkommet endnu. Siden er skrevet til den første version: de filer, kommandoer og arkiver, den nævner, virker ikke før.`,
	repository: '{file} i arkivet',
	results: {
		title: 'Søgning',
		found: { one: '{count} afsnit for »{query}«', other: '{count} afsnit for »{query}«' },
		none: 'Intet indeholder »{query}«.',
		failed: 'Søgeindekset kunne ikke indlæses. Skriv igen for at prøve en gang til.',
		in: 'i {page}'
	}
};
