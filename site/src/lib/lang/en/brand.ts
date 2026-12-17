import { NAME } from '#lib/brand.ts';
import type { BrandCopy } from '../types.ts';

export const BRAND: BrandCopy = {
	title: `${NAME} logo and brand kit`,
	description: `How the ${NAME} logo was drawn, from the first sketch to the fifty bars of the Voice, and every file to download: SVG, PNG, colours and guidelines.`,
	heading: 'A knob\nand its sound.',
	lead: `${NAME} puts a whole console in everyone’s hands. Its logo shows that gesture: turn a knob, and the sound answers.`,
	kit: 'Download the kit',
	choose: 'Pick one file',
	steps: {
		knob: {
			title: 'First, a knob.',
			text: 'A black knob, a white pointer, and a ring that opens where the pointer points. That opening stayed in every drawing that followed. The circle never closes. Neither does the code.'
		},
		colours: {
			title: 'Then the colours of the pads.',
			text: 'Another sketch showed eight pads, each in its own colour. The knob borrowed them, and its ring was cut into pieces.'
		},
		sound: {
			title: 'Then the sound.',
			text: 'Next to it, a ring of bars showed sound by itself, with nothing in the middle. The two ideas became one: a knob at the centre, and the sound that answers it all around.'
		},
		bars: {
			title: 'Fifteen, thirteen or eleven?',
			text: 'The drawing was tried with fifteen bars, thirteen and eleven. Thirteen stayed, in the colours of the pads. The longest is twice the shortest, and the opening follows the pointer: 45°, to the upper right.'
		},
		voice: {
			title: 'Now unroll the ring.',
			text: 'And there is the Voice. In the Iliad, Stentor is the herald of the Greeks, as loud as fifty men together: fifty bars, one voice. Open says the rest: the code is open, and anyone can take part.'
		}
	},
	aside: {
		title: 'Left on the sheet.',
		text: 'Other ideas were drawn, on white, on black, and as small as in a browser tab. Here are six of them, next to the one that stayed.',
		kept: 'A knob and thirteen bars',
		names: {
			onAir: 'On air',
			capOnChannels: 'A fader on its channels',
			threeFaders: 'Three faders',
			padOnAir: 'A pad on air',
			padsAndKnob: 'Eight pads around a knob',
			lamps: 'A knob and its level lamps'
		}
	},
	colours: {
		title: 'Colour is sound.',
		lead: 'White, light grey and ink fill nine tenths of the surface. Colour arrives when something sounds, lights up or is touched.',
		text: 'The first plan of the interface was what any dark audio application gets: a near-black background, one violet accent, rounded cards. It said nothing about a mixing desk. The colours of the channels took the place of the accent, and violet is now for the main button and links only.',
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
		title: 'Lettering from the radio.',
		text: 'Radio Canada was drawn for the screens of a public broadcaster. Its shapes are open, it has every French accent, and its figures are all the same width: a clock or a level changes without a tremble.',
		others: 'It writes neither Russian nor Chinese: on those pages, the site adds Onest and Noto Sans SC to it.',
		licence: 'It is free, under the [SIL Open Font License](https://openfontlicense.org/). Get it from [Google Fonts](https://fonts.google.com/specimen/Radio+Canada) or from [its repository](https://github.com/cbcrc/radiocanadafonts).'
	},
	files: {
		title: 'Take what you need.',
		text: 'An SVG stays sharp at any size. The PNG files have a transparent background.',
		light: 'Light ground',
		dark: 'Dark ground',
		everything: { name: 'The whole kit', use: 'The logos in SVG and PNG, the colours, and the guidelines in English and French.' },
		guidelines: { name: 'The brand guidelines', fr: 'In French', en: 'In English' },
		tokens: 'Colours, sizes and durations, for your code',
		again: 'Turn it again',
		items: {
			horizontal: { name: 'Horizontal logo', use: 'The first one to use: the mark and the name travel together whenever there is room.' },
			stacked: { name: 'Stacked logo', use: 'Posters, stickers, square formats.' },
			mark: { name: 'Mark alone', use: 'Icon, avatar, favicon. From 40 px.' },
			small: { name: 'Mark for small sizes', use: 'Under 40 px, its own drawing: nine thicker bars.' },
			oneColour: { name: 'One colour', use: 'Engraving, stamps, one-colour printing.' },
			animated: { name: 'Animated mark', use: 'The opening of an application or of a video, in 1.2 s.' },
			voice: { name: 'The Voice', use: 'Always whole, always in this order, never stretched, and never in place of the logo.' }
		}
	},
	rules: {
		title: 'Room to breathe.',
		space: { title: 'Free space', text: 'At least one knob radius, on every side.' },
		size: { title: 'Smallest size', text: 'Horizontal logo: 120 px or 30 mm wide. Mark: 16 px or 5 mm.' },
		name: { title: 'The name', text: `${NAME}, one word, two capitals. Never “Open Stentor”, “OPENSTENTOR” or “OS”.` },
		never: {
			title: 'What we never do to it.',
			items: { recolour: 'Change its colours', tilt: 'Tilt it', stretch: 'Stretch it', shadow: 'Add a shadow', close: 'Close the circle', busy: 'Put it on a busy ground' }
		}
	},
	rights: {
		title: 'What you may do with it.',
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
		more: 'Read the full text'
	}
};
