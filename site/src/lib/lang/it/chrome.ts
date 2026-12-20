import { NAME } from '#lib/brand.ts';
import type { Chrome } from '../types.ts';

export const CHROME: Chrome = {
	features: 'Funzioni',
	tour: 'Visita',
	docs: 'Aiuto',
	guides: 'Guide',
	linux: 'Usare il RØDECaster Pro II su Linux',
	tests: 'Test',
	download: 'Scarica',
	main: 'Navigazione principale',
	more: 'Piè di pagina',
	motto: ['Forte e chiaro,', 'libero come l’aria'],
	story: 'Nell’Iliade Stentore grida forte quanto cinquanta uomini, per questo il disegno ha cinquanta barre.',
	brandStory: 'La storia del logo',
	brand: 'Logo e identità visiva',
	sourceSoon: 'Il codice sorgente sarà pubblicato con la prima versione.',
	skip: 'Vai al contenuto',
	legal:
		`${NAME} è un progetto indipendente. Non è affiliato a RØDE Microphones, né approvato o sostenuto da questa società. RØDE e RØDECaster sono marchi del rispettivo titolare. La console mostrata su questo sito è il RØDECaster Pro II, progettato e prodotto da RØDE.`,
	licence: ['Software libero con', 'licenza Mozilla Public License 2.0'],
	reserved: 'Il nome e il logo sono riservati.',
	source: 'Codice sorgente',
	thirdParty: 'Opere di terzi',
	licencePage: 'Licenza',
	footer: { app: 'Programma', docs: 'Documentazione', project: 'Progetto', legal: 'Aspetti legali' },
	language: 'Lingua',
	languages: 'Lingue',
	theme: 'Tema',
	themes: { system: 'Sistema', light: 'Chiaro', dark: 'Scuro' },
	breadcrumb: 'Percorso di navigazione',
	legalNotice: 'Note legali',
	english: 'in inglese',
	social: `${NAME}, software indipendente per la RØDECaster Pro II, una console progettata e prodotta da RØDE.`,
	byline: 'Per la RØDECaster Pro II di RØDE. Progetto indipendente.',
	errors: {
		missing: {
			title: 'Questa pagina non esiste',
			seo: 'Pagina non trovata',
			text: 'L’indirizzo potrebbe essere cambiato quando è stata aggiornata la documentazione. Cercala nelle [pagine di aiuto](docs) oppure riparti dalla [home page](home).'
		},
		failed: 'Non è stato possibile mostrare questa pagina',
		home: 'Vai alla home page'
	}
};
