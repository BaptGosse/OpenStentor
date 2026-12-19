import type { CreditsCopy } from '../types.ts';

export const CREDITS: CreditsCopy = {
	title: 'Werke Dritter',
	description: 'Die Schriften, Bibliotheken und Bilder anderer, die diese Seiten enthalten, jeweils mit Version, Urhebern, Lizenz und Herkunft.',
	heading: 'Werke anderer in diesen Seiten',
	lead: 'Diese Seiten enthalten Schriften, Bibliotheken und Bilder, die andere teilen wollten. Hier steht jedes Werk mit seiner Lizenz. Danke an ihre Urheber.',
	download: 'Als Textdatei herunterladen',
	downloadText: 'Dieselben Hinweise in einer Datei, so wie ihre Lizenzen verlangen, sie beizubehalten.',
	kinds: { typeface: 'Schriften', library: 'Bibliotheken', picture: 'Bilder' },
	uses: {
		radioCanada: 'Die Schrift aller Seiten.',
		onest: 'Die kyrillischen Buchstaben der russischen Seiten.',
		notoSansSC: 'Die Schriftzeichen der chinesischen Seiten, auf die verwendeten gekürzt.',
		three: 'Zeichnet die Konsole dreidimensional auf der Startseite.',
		svelte: 'Baut die Seiten und lässt sie reagieren.',
		kit: 'Macht aus den Seiten eine Website: Adressen, Links und Laden.',
		devalue: 'Bringt die Daten jeder Seite vom Bau in den Browser.',
		clsx: 'Fügt die Namen der Stile eines Elements zusammen, für Svelte.',
		twemoji: 'Die Flaggen des Sprachmenüs.'
	},
	version: 'Version',
	author: 'Urheber',
	licence: 'Lizenz',
	source: 'Quelle',
	read: 'Lizenz lesen',
	app: 'Die Anwendung dankt den Projekten, auf die sie sich stützt, in ihrer eigenen Liste:'
};
