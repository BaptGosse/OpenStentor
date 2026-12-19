import { NAME } from '#lib/brand.ts';
import type { Chrome } from '../types.ts';

export const CHROME: Chrome = {
	features: 'Functies',
	tour: 'Rondleiding',
	docs: 'Help',
	guides: 'Handleidingen',
	linux: 'De RØDECaster Pro II gebruiken op Linux',
	tests: 'Tests',
	download: 'Downloaden',
	main: 'Hoofdnavigatie',
	more: 'Voettekst',
	motto: ['Luid en duidelijk,', 'vrij als de wind'],
	story: 'In de Ilias schreeuwt Stentor zo hard als vijftig mannen, daarom heeft de tekening vijftig balken.',
	brandStory: 'Hoe het logo ontstond',
	brand: 'Logo en huisstijl',
	skip: 'Naar de inhoud',
	legal:
		`${NAME} is een onafhankelijk project. Het is niet gelieerd aan RØDE Microphones en wordt door dat bedrijf niet goedgekeurd of ondersteund. RØDE en RØDECaster zijn handelsmerken van hun eigenaar. De console op deze site is de RØDECaster Pro II, ontworpen en gemaakt door RØDE.`,
	licence: ['Vrije software onder de', 'Mozilla Public License, versie 2.0'],
	reserved: 'Alle rechten op de naam en het logo voorbehouden.',
	source: 'Broncode',
	sourceSoon: 'De broncode wordt met de eerste versie gepubliceerd.',
	thirdParty: 'Werk van derden',
	licencePage: 'Licentie',
	footer: { app: 'Programma', docs: 'Documentatie', project: 'Over het project', legal: 'Juridisch' },
	language: 'Taal',
	languages: 'Talen',
	theme: 'Thema',
	themes: { system: 'Systeem', light: 'Licht', dark: 'Donker' },
	breadcrumb: 'Kruimelpad',
	legalNotice: 'Juridische informatie',
	english: 'in het Engels',
	social: `${NAME}, onafhankelijke software voor de RØDECaster Pro II, een console ontworpen en gebouwd door RØDE.`,
	byline: 'Voor de RØDECaster Pro II van RØDE. Onafhankelijk project.',
	errors: {
		missing: {
			title: 'Deze pagina bestaat niet',
			seo: 'Pagina niet gevonden',
			text: 'Het adres is misschien veranderd toen de documentatie werd bijgewerkt. Zoek de pagina in de [help](docs) of begin opnieuw op de [startpagina](home).'
		},
		failed: 'Deze pagina kon niet worden getoond',
		home: 'Naar de startpagina'
	}
};
