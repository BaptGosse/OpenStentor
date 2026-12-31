import { NAME } from '#lib/brand.ts';
import type { LicenceCopy } from '../types.ts';

export const LICENCE: LicenceCopy = {
	title: 'Licence and reserved rights',
	description: `What the Mozilla Public License 2.0 lets you do with the code of ${NAME}, what it asks in return, and what stays reserved, with examples of reuse.`,
	heading: 'The licence, in plain words',
	lead: `The code of ${NAME} is free software under the Mozilla Public License 2.0. Its name and its signs are not under that licence. Here is what each allows, with examples.`,
	advice: 'This page is not legal advice: only the texts linked at the bottom bind.',
	mpl: {
		title: 'The code: Mozilla Public License 2.0',
		text: `It covers the source code of ${NAME}. Its rule works file by file: the files of the project stay free, and what you write yourself stays yours.`,
		may: {
			title: 'You may',
			items: [
				'Use it for any purpose, at home or at work, without paying.',
				'Read it, copy it, change it, and share it, changed or not.',
				'Combine it with your own code in a larger program, and share that program under terms of your choice, as long as the files of the project keep the MPL.',
				'Put the new files you write, with no code of the project in them, under any licence.',
				'Count on a patent licence: each contributor also grants the patents of theirs that their code needs. Someone who sues, claiming that the software infringes a patent, loses the rights the licence gave them (section 5.2).'
			]
		},
		asks: {
			title: 'In return, when you share it',
			text: 'Using it, or changing it for yourself, asks nothing. These conditions apply when you give a copy to others, as source code or as a program.',
			items: [
				'The files of the project that you share, changed or not, stay under the MPL 2.0.',
				'Whoever gets the program from you can get the source code of these files, at no more than the cost of sending it, and you tell them how.',
				'Keep the notices: the licence, the copyright lines and the disclaimers stay as they are (section 3.4).',
				'Do not restrict the rights that the licence gives to the people who get it from you.'
			]
		},
		not: {
			title: 'What it does not give',
			items: [
				'Any right to the name, the logo or the other signs of the project: the licence says so itself (section 2.3).',
				'Any warranty: the software comes as it is, and its contributors are not liable for what it does (sections 6 and 7).'
			]
		}
	},
	reserved: {
		title: 'What stays reserved',
		text: 'These are not under the MPL. They belong to {holder}, all rights reserved. [The brand page](brand) gives their files and the rules for using them.',
		items: [`The name ${NAME}.`, 'Its logo, the knob and its thirteen bars.', 'The Voice, the fifty bars.', 'Its motto.', 'The drawings in `assets/logo` and `assets/icons`, and the guidelines in `docs/brand`.'],
		tokens: 'The other files of these folders, `tokens.css`, `tokens.json` and the scripts, are under the licence of the code.',
		consoles: 'The consoles drawn in the application, in its pictures and in the guidelines are products of RØDE. Their appearance is not ours: nothing here, and nothing in the licence of the code, gives you a right over it.'
	},
	examples: {
		title: 'Examples',
		text: 'Each answer comes from the MPL 2.0 and from `TRADEMARKS.md`. “Ask first” means that you need written permission.',
		verdicts: { yes: 'Yes', if: 'Yes, if', ask: 'Ask first' },
		cases: {
			use: { case: 'Use it for shows that earn money, or at work', answer: 'Using it asks nothing, whatever the purpose.' },
			package: { case: 'Package it for a Linux distribution or a store', answer: 'With its name and icon, and only the changes that packaging requires. Tell users where to get the source code, your patches included.' },
			video: { case: 'Make a video tutorial that shows the application', answer: 'Showing it, teaching it and naming it need no permission. The name and the logo may appear as they are.' },
			article: { case: 'Write an article with the logo in it', answer: 'Take the files of [the brand page](brand) and use them as they are drawn, by its rules.' },
			fork: {
				case: 'Publish your own version, under another name and icon',
				answer: `The files of the project that you changed stay under the MPL, with their source code available. Your version takes its own name, icon and application identifier, and may say that it is “based on ${NAME}”.`
			},
			file: {
				case: 'Put one of its files, or a whole crate, in another program, even a closed one',
				answer: 'That code stays under the MPL: keep its notices, and make its source code, with your changes, available to those who get your program. Your own files can be under the licence you choose.'
			},
			support: { case: 'Sell support or installation', answer: `Make it clear that the offer comes from you alone (section 3.5), charge for your work and not for ${NAME} itself, and do not suggest that the project approves you.` },
			renamed: { case: `Publish a modified version still called ${NAME}`, answer: 'A modified version takes its own name, its own icon and its own application identifier. Only the changes that packaging requires keep the name.' },
			sell: { case: `Sell ${NAME}, or a product built on it, under its name or logo`, answer: 'The licence of the code allows a sale, but the name and the signs need written permission.' },
			approved: { case: 'Present your product as supported or approved by the project', answer: `That needs written permission. Saying in plain text that it “works with ${NAME}” does not.` },
			signs: { case: 'Use the logo, the Voice or the motto for your own project', answer: 'They belong to their holder, all rights reserved, and are not under the MPL.' }
		}
	},
	texts: {
		title: 'The texts that bind',
		licence: 'The Mozilla Public License 2.0, in full',
		faq: 'Questions and answers about the MPL 2.0, by Mozilla',
		trademarks: '`TRADEMARKS.md`, the rules of the name and the signs',
		credits: 'The works of others in these pages keep their own licences: see [the third-party works](credits).'
	}
};
