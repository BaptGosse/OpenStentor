import { NAME } from '#lib/brand.ts';
import type { Chrome } from '../types.ts';

export const CHROME: Chrome = {
	features: 'Features',
	tour: 'Tour',
	docs: 'Help',
	guides: 'Guides',
	linux: 'Use the RØDECaster Pro II on Linux',
	tests: 'Tests',
	download: 'Download',
	main: 'Main',
	more: 'Footer',
	motto: ['Loud, clear', 'and free as the air'],
	story: 'In the Iliad, Stentor shouts as loud as fifty men, so the drawing has fifty bars.',
	brandStory: 'How the logo was drawn',
	brand: 'Logo and brand kit',
	skip: 'Skip to the content',
	legal:
		`${NAME} is an independent project. It is not affiliated with, endorsed by or supported by RØDE Microphones. RØDE and RØDECaster are trademarks of their owner. The console shown on this site is the RØDECaster Pro II, designed and made by RØDE.`,
	licence: ['Free software under the', 'Mozilla Public License 2.0'],
	reserved: 'The name and the logo are reserved.',
	source: 'Source code',
	sourceSoon: 'The source code will be published with the first version.',
	thirdParty: 'Third-party works',
	licencePage: 'Licence',
	footer: { app: 'Application', docs: 'Documentation', project: 'Project', legal: 'Legal' },
	language: 'Language',
	languages: 'Languages',
	theme: 'Theme',
	themes: { system: 'System', light: 'Light', dark: 'Dark' },
	breadcrumb: 'Breadcrumb',
	legalNotice: 'Legal notice',
	english: 'in English',
	social: `${NAME}, independent software for the RØDECaster Pro II, a console designed and made by RØDE.`,
	byline: 'For the RØDECaster Pro II by RØDE. Independent project.',
	errors: {
		missing: {
			title: 'This page does not exist',
			seo: 'Page not found',
			text: 'Its address may have changed when the documentation was updated. Look for it in the [docs](docs), or start again from the [home page](home).'
		},
		failed: 'This page could not be displayed',
		home: 'Go to the home page'
	}
};
