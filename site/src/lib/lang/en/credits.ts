import type { CreditsCopy } from '../types.ts';

export const CREDITS: CreditsCopy = {
	title: 'Third-party works',
	description: 'The typefaces, libraries and pictures by others that these pages carry, each with its version, its authors, its licence and where it comes from.',
	heading: 'Works by others in these pages',
	lead: 'These pages carry typefaces, libraries and pictures that other people chose to share. Here is each one, with its licence. Thanks to their authors.',
	download: 'Download as a text file',
	downloadText: 'The same notices in one file, as their licences ask to keep them.',
	kinds: { typeface: 'Typefaces', library: 'Libraries', picture: 'Pictures' },
	uses: {
		radioCanada: 'The typeface of every page.',
		onest: 'The Cyrillic letters of the Russian pages.',
		notoSansSC: 'The characters of the Chinese pages, cut to the ones they use.',
		three: 'Draws the console in three dimensions on the home page.',
		svelte: 'Builds the pages and makes them respond.',
		kit: 'Turns the pages into a site: addresses, links and loading.',
		devalue: 'Carries the data of each page from the build to the browser.',
		clsx: 'Joins the names of the styles of an element, for Svelte.',
		twemoji: 'The flags of the menu of languages.'
	},
	version: 'Version',
	author: 'Authors',
	licence: 'Licence',
	source: 'Source',
	read: 'Read the licence',
	app: 'The application thanks the projects it relies on in its own list:'
};
