import { NAME } from '#lib/brand.ts';
import type { Chrome } from '../types.ts';

export const CHROME: Chrome = {
	features: 'Funktioner',
	tour: 'Rundtur',
	docs: 'Hjælp',
	guides: 'Guides',
	linux: 'Brug RØDECaster Pro II på Linux',
	tests: 'Tests',
	download: 'Download',
	main: 'Hovedmenu',
	more: 'Sidefod',
	motto: ['Højt, klart', 'og frit som en fugl'],
	story: 'I Iliaden råber Stentor lige så højt som halvtreds mænd, derfor har tegningen halvtreds streger.',
	brandStory: 'Sådan blev logoet til',
	brand: 'Logo og designguide',
	skip: 'Gå til indholdet',
	legal:
		`${NAME} er et uafhængigt projekt. Det er ikke tilknyttet RØDE Microphones og er hverken godkendt eller understøttet af virksomheden. RØDE og RØDECaster er varemærker, der tilhører deres ejer. Konsollen på dette websted er RØDECaster Pro II, udviklet og fremstillet af RØDE.`,
	sourceSoon: 'Kildekoden udgives sammen med den første version.',
	licence: ['Fri software under', 'Mozilla Public License, version 2.0'],
	reserved: 'Alle rettigheder til navn og logo forbeholdes.',
	source: 'Kildekode',
	thirdParty: 'Tredjepartsværker',
	licencePage: 'Licens',
	footer: { app: 'Programmet', docs: 'Dokumentation', project: 'Projektet', legal: 'Juridisk' },
	language: 'Sprog',
	languages: 'Sprog',
	theme: 'Tema',
	themes: { system: 'System', light: 'Lyst', dark: 'Mørkt' },
	breadcrumb: 'Brødkrummesti',
	legalNotice: 'Juridiske oplysninger',
	english: 'på engelsk',
	social: `${NAME}, uafhængig software til RØDECaster Pro II, en konsol designet og fremstillet af RØDE.`,
	byline: 'Til RØDECaster Pro II fra RØDE. Uafhængigt projekt.',
	errors: {
		missing: {
			title: 'Siden findes ikke',
			seo: 'Siden blev ikke fundet',
			text: 'Adressen kan være ændret, da dokumentationen blev opdateret. Led efter siden i [hjælpen](docs), eller begynd forfra på [forsiden](home).'
		},
		failed: 'Siden kunne ikke vises',
		home: 'Gå til forsiden'
	}
};
