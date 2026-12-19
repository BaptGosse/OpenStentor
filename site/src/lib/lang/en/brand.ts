import { NAME } from '#lib/brand.ts';
import type { BrandCopy } from '../types.ts';

export const BRAND: BrandCopy = {
	title: `${NAME} logo and brand kit`,
	description: `How the ${NAME} logo was drawn, from the first sketch to the fifty bars of the Voice, and every file to download: SVG, PNG, colours and guidelines.`,
	heading: 'Logo and\nbrand kit',
	lead: `The logo is a knob with bars of sound around it. On a console you turn a knob and hear the result, and ${NAME} lets you do the same from a computer.`,
	kit: 'Download the kit',
	choose: 'Pick one file',
	steps: {
		knob: {
			title: 'The first drawing',
			text: 'It was a black knob with a white pointer, inside a ring left open where the pointer points. Every later drawing kept that opening, as a reminder that the code is open.'
		},
		colours: {
			title: 'The colours of the pads',
			text: 'Another sketch showed eight pads, each in its own colour. The knob took their colours, and its ring was cut into pieces.'
		},
		sound: {
			title: 'The bars of sound',
			text: 'There was also a ring of bars that stood for sound, with nothing in the middle. The knob was placed at the centre, and the bars replaced its ring.'
		},
		bars: {
			title: 'Thirteen bars',
			text: 'Thirteen is the number of notes in an octave, from one C to the next: twelve semitones, then the first note again, one octave higher. The ring follows that octave. Its first and last bars are the same length, like the two Cs. The longest is twice the shortest, just as a note one octave up vibrates twice as fast. The colours of the pads go once round the colour wheel, from orange back to red, and the opening follows the pointer, at 45° to the upper right.'
		},
		voice: {
			title: 'The Voice',
			text: 'This is the ring laid flat, with fifty bars. The number comes from the Iliad, where Stentor, the herald of the Greeks, shouts as loud as fifty men together. The software is named after him, with “Open” in front because the code is open and anyone can take part.'
		}
	},
	colours: {
		title: 'Colours',
		lead: 'White, light grey and ink fill nine tenths of the surface. Bright colours are for things that make sound, things that light up and things you can touch.',
		text: 'The first design of the interface looked like many dark audio applications, with a near-black background, a violet accent and rounded cards. Nothing in it suggested a mixing desk. The colours of the channels therefore replaced the accent, and violet is now only used for the main button and links.',
		press: 'Press a colour to copy its value.',
		copied: '{value} copied',
		names: { paper: 'Paper', mist: 'Mist', ink: 'Ink', graphite: 'Graphite', violet: 'Violet', blue: 'Blue', teal: 'Teal', green: 'Green', sun: 'Sun', coral: 'Coral', raspberry: 'Raspberry' },
		roles: {
			ground: 'The ground',
			second: 'The second ground',
			text: 'Text, and the dark ground',
			soft: 'Text that comes second',
			action: 'The main button and links',
			titles: 'Large titles on paper, text on ink',
			shapes: 'Shapes on paper, text on ink'
		}
	},
	typeface: {
		title: 'The typeface',
		text: 'Radio Canada was drawn for the screens of a public broadcaster. Its letters have open shapes and it has every French accent. Because its figures are all the same width, a clock or a level can run without the text moving.',
		others: 'It has no Russian or Chinese. In those two languages, the site also uses Onest and Noto Sans SC.',
		licence: 'It is free, under the [SIL Open Font License](https://openfontlicense.org/). You can get it from [Google Fonts](https://fonts.google.com/specimen/Radio+Canada) or from [its repository](https://github.com/cbcrc/radiocanadafonts).'
	},
	files: {
		title: 'Files to download',
		text: 'The SVG files stay sharp at any size, and the PNG files have a transparent background.',
		light: 'Light ground',
		dark: 'Dark ground',
		everything: { name: 'The whole kit', use: 'The logos in SVG and PNG, the colours, and the guidelines in English and French.' },
		guidelines: { name: 'The brand guidelines', fr: 'In French', en: 'In English' },
		tokens: 'Colours, sizes and durations, for your code',
		again: 'Play again',
		items: {
			horizontal: { name: 'Horizontal logo', use: 'The one to use first, whenever there is room for the name.' },
			stacked: { name: 'Stacked logo', use: 'Posters, stickers, square formats.' },
			mark: { name: 'Mark alone', use: 'Icon, avatar, favicon. From 40 px.' },
			small: { name: 'Mark for small sizes', use: 'Under 40 px, its own drawing: nine thicker bars.' },
			oneColour: { name: 'One colour', use: 'Engraving, stamps, one-colour printing.' },
			greyscale: { name: 'Greyscale logo', use: 'Printing in black and white, a document or a newspaper without colour. Each bar keeps its own shade.' },
			greyMark: { name: 'Greyscale mark', use: 'The mark alone, for the same uses, from 40 px.' },
			animated: { name: 'Animated mark', use: 'The opening of an application or of a video, in 1.2 s.' },
			voice: { name: 'The Voice', use: 'Use it whole and without stretching it, with the bars in this order. It does not replace the logo.' }
		}
	},
	rules: {
		title: 'How to use it',
		space: { title: 'Free space', text: 'Leave at least one knob radius on every side.' },
		size: { title: 'Smallest size', text: 'Horizontal logo: 120 px or 30 mm wide. Mark: 16 px or 5 mm.' },
		name: { title: 'The name', text: `${NAME}, one word, two capitals. Never “Open Stentor”, “OPENSTENTOR” or “OS”.` },
		never: {
			title: 'What to avoid',
			items: { recolour: 'Change its colours', tilt: 'Tilt it', stretch: 'Stretch it', shadow: 'Add a shadow', close: 'Close the circle', busy: 'Put it on a busy ground' }
		}
	},
	rights: {
		title: 'What you may do with it',
		text: 'The code is free software, under the MPL 2.0. The name, the logo, the Voice, the motto and the guidelines are not part of that licence: they belong to their author, all rights reserved. The files tokens.css and tokens.json do follow the licence of the code.',
		may: {
			title: 'Without asking',
			items: [
				`Use and share ${NAME} as it is published here, with its name and logo, at no charge.`,
				'Package it for a distribution or a store, with the changes that packaging requires.',
				`Write about it, teach it, show it, and say in plain text that your work is “based on ${NAME}” or “works with ${NAME}”.`
			]
		},
		ask: {
			title: 'Only with written permission',
			items: [
				'Publish a modified version under this name, under a name that can be mistaken for it, or with these signs. A modified version takes its own name, its own icon and its own application identifier.',
				`Sell ${NAME}, or a product built on it, under this name or with these signs.`,
				'Suggest that the project supports or approves your product.'
			]
		},
		more: 'Read the full text',
		licence: 'The licence in plain words, with examples'
	}
};
