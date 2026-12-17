import { COMPATIBLE, NAME } from '#lib/brand.ts';
import type { DocsCopy } from '../types.ts';

export const DOCS: DocsCopy = {
	title: `Aiuto di ${NAME}: guide, installazione e automazione`,
	description: `Guide per il ${COMPATIBLE} su Linux, come installare e usare ${NAME}, su quali sistemi funziona e come automatizzarlo con gli script.`,
	heading: 'Aiuto',
	guides: 'Guide',
	using: 'Installare e usare',
	pages: {
		install: {
			description: `Installare ${NAME} su Linux: il pacchetto per Fedora, Debian o Arch, un AppImage, Flatpak o Nix, poi l’impostazione che evita il blocco della console.`,
			summary: 'Pacchetti, repository e file per ogni sistema, accesso alla console e protezione dai blocchi.'
		},
		automation: {
			description: `Controllare il ${COMPATIBLE} con gli script e ${NAME}: riga di comando, socket locale, WebSocket, OSC e MIDI, con esempi per shell, Python, OBS e Stream Deck.`,
			summary: 'Riga di comando, socket locale, WebSocket, OSC e MIDI, con esempi per shell, Python, OBS e Stream Deck.'
		},
		platforms: {
			description: `Per quali sistemi e processori è compilato ${NAME}, cosa cambia su Linux, Windows, macOS e BSD e cosa è stato provato finora su una console vera.`,
			summary: 'I sistemi e i processori per cui è compilato, cosa cambia fra l’uno e l’altro e cosa è stato provato su una console vera.'
		}
	},
	search: 'Cerca nell’aiuto',
	navigation: 'Aiuto',
	onThisPage: 'In questa pagina',
	table: 'Tabella',
	soon: `${NAME} non è ancora uscito. Questa pagina è scritta per la sua prima versione: i file, i comandi e i repository che nomina non funzionano prima.`,
	repository: '{file} nel repository',
	results: {
		title: 'Ricerca',
		found: { one: '{count} sezione per «{query}»', other: '{count} sezioni per «{query}»' },
		none: 'Nessuna sezione contiene «{query}».',
		failed: 'L’indice di ricerca non si è potuto caricare. Scrivi di nuovo per riprovare.',
		in: 'in {page}'
	}
};
