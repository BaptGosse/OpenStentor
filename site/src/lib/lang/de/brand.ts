import { NAME } from '#lib/brand.ts';
import type { BrandCopy } from '../types.ts';

export const BRAND: BrandCopy = {
	title: `Logo und Gestaltung von ${NAME}`,
	description: `Wie das Logo von ${NAME} entstand, von der ersten Skizze bis zu den fünfzig Balken der Stimme. Mit allen Dateien: SVG, PNG, Farben und Richtlinien.`,
	heading: 'Ein Drehregler\nund sein Klang.',
	lead: `${NAME} gibt allen eine ganze Konsole in die Hand. Das Logo zeigt genau diese Geste: Du drehst an einem Regler, und der Klang antwortet.`,
	kit: 'Paket herunterladen',
	choose: 'Einzelne Datei wählen',
	steps: {
		knob: {
			title: 'Erst ein Drehregler.',
			text: 'Ein schwarzer Regler, ein weißer Zeiger und ein Ring, der sich dort öffnet, wo der Zeiger hinzeigt. Diese Öffnung ist in allen späteren Zeichnungen geblieben. Der Kreis schließt sich nie. Der Code auch nicht.'
		},
		colours: {
			title: 'Dann die Farben der Pads.',
			text: 'Eine andere Skizze zeigte acht Pads, jedes in seiner Farbe. Der Drehregler hat sie übernommen, und sein Ring wurde in Stücke geteilt.'
		},
		sound: {
			title: 'Dann der Klang.',
			text: 'Daneben zeigte ein Ring aus Balken nur den Klang, mit nichts in der Mitte. Aus beiden Ideen wurde eine: in der Mitte der Drehregler, ringsum der Klang, der ihm antwortet.'
		},
		bars: {
			title: 'Fünfzehn, dreizehn oder elf?',
			text: 'Die Zeichnung wurde mit fünfzehn, dreizehn und elf Balken ausprobiert. Geblieben sind dreizehn, in den Farben der Pads. Der längste ist doppelt so lang wie der kürzeste, und die Öffnung folgt dem Zeiger: 45° nach rechts oben.'
		},
		voice: {
			title: 'Jetzt den Ring abrollen.',
			text: 'Und da ist sie, die Stimme. In der Ilias ist Stentor der Herold der Griechen und so laut wie fünfzig Männer zusammen: fünfzig Balken, eine Stimme. Open sagt den Rest: Der Code ist offen, und alle können mitmachen.'
		}
	},
	aside: {
		title: 'Auf dem Papier geblieben.',
		text: 'Es wurden noch andere Ideen gezeichnet, auf Weiß, auf Schwarz und so klein wie in einem Browser-Tab. Hier sind sechs davon, neben der einen, die geblieben ist.',
		kept: 'Ein Drehregler und dreizehn Balken',
		names: {
			onAir: 'Auf Sendung',
			capOnChannels: 'Ein Fader auf seinen Kanälen',
			threeFaders: 'Drei Fader',
			padOnAir: 'Ein Pad auf Sendung',
			padsAndKnob: 'Acht Pads um einen Drehregler',
			lamps: 'Ein Drehregler mit Pegelleuchten'
		}
	},
	colours: {
		title: 'Farbe ist Klang.',
		lead: 'Weiß, Hellgrau und Tinte füllen neun Zehntel der Fläche. Farbe kommt erst, wenn etwas klingt, leuchtet oder berührt wird.',
		text: 'Der erste Entwurf der Oberfläche sah aus wie jede dunkle Audio-App: fast schwarzer Grund, ein violetter Akzent, abgerundete Karten. Über ein Mischpult sagte er nichts. An die Stelle des Akzents traten die Farben der Kanäle, und Violett gehört jetzt nur noch der wichtigsten Schaltfläche und den Links.',
		press: 'Wähle eine Farbe, um ihren Wert zu kopieren.',
		copied: '{value} kopiert',
		names: { paper: 'Papier', mist: 'Nebel', ink: 'Tinte', graphite: 'Graphit', violet: 'Violett', blue: 'Blau', teal: 'Türkis', green: 'Grün', sun: 'Sonne', coral: 'Koralle', raspberry: 'Himbeere' },
		roles: {
			ground: 'Der Grund',
			second: 'Der zweite Grund',
			text: 'Text und dunkler Grund',
			soft: 'Text in zweiter Reihe',
			action: 'Wichtigste Schaltfläche und Links',
			titles: 'Große Titel auf Papier, Text auf Tinte',
			shapes: 'Formen auf Papier, Text auf Tinte'
		}
	},
	typeface: {
		title: 'Eine Schrift vom Rundfunk.',
		text: 'Radio Canada wurde für die Bildschirme eines öffentlichen Rundfunks gezeichnet. Ihre Formen sind offen, sie kennt alle französischen Akzente, und ihre Ziffern sind alle gleich breit: Eine Uhr oder ein Pegel ändert sich, ohne zu zittern.',
		others: 'Russisch und Chinesisch schreibt sie nicht: Auf diesen Seiten kommen Onest und Noto Sans SC dazu.',
		licence: 'Sie ist frei, unter der [SIL Open Font License](https://openfontlicense.org/). Du bekommst sie bei [Google Fonts](https://fonts.google.com/specimen/Radio+Canada) oder in [ihrem Repository](https://github.com/cbcrc/radiocanadafonts).'
	},
	files: {
		title: 'Nimm, was du brauchst.',
		text: 'Ein SVG bleibt in jeder Größe scharf. Die PNG-Dateien haben einen transparenten Hintergrund.',
		light: 'Heller Grund',
		dark: 'Dunkler Grund',
		everything: { name: 'Das ganze Paket', use: 'Die Logos als SVG und PNG, die Farben und die Richtlinien auf Englisch und Französisch.' },
		guidelines: { name: 'Die Gestaltungsrichtlinien', fr: 'Auf Französisch', en: 'Auf Englisch' },
		tokens: 'Farben, Größen und Zeiten für deinen Code',
		again: 'Noch einmal drehen',
		items: {
			horizontal: { name: 'Logo, waagerecht', use: 'Immer die erste Wahl: Zeichen und Name gehören zusammen, solange Platz ist.' },
			stacked: { name: 'Logo, gestapelt', use: 'Plakate, Aufkleber, quadratische Formate.' },
			mark: { name: 'Nur das Zeichen', use: 'Icon, Avatar, Favicon. Ab 40 px.' },
			small: { name: 'Das Zeichen in klein', use: 'Unter 40 px eine eigene Zeichnung: neun dickere Balken.' },
			oneColour: { name: 'Einfarbig', use: 'Gravur, Stempel, einfarbiger Druck.' },
			animated: { name: 'Das bewegte Zeichen', use: 'Für den Start einer Anwendung oder eines Videos, 1,2 s lang.' },
			voice: { name: 'Die Stimme', use: 'Immer ganz, immer in dieser Reihenfolge, nie gestreckt und nie anstelle des Logos.' }
		}
	},
	rules: {
		title: 'Luft zum Atmen.',
		space: { title: 'Freiraum', text: 'Mindestens ein Radius des Drehreglers, auf jeder Seite.' },
		size: { title: 'Kleinste Größe', text: 'Waagerechtes Logo: 120 px oder 30 mm breit. Zeichen: 16 px oder 5 mm.' },
		name: { title: 'Der Name', text: `${NAME}, ein Wort, zwei Großbuchstaben. Nie „Open Stentor“, „OPENSTENTOR“ oder „OS“.` },
		never: {
			title: 'Was wir ihm nie antun.',
			items: { recolour: 'Die Farben ändern', tilt: 'Es kippen', stretch: 'Es verzerren', shadow: 'Einen Schatten geben', close: 'Den Kreis schließen', busy: 'Auf unruhigen Grund setzen' }
		}
	},
	rights: {
		title: 'Was du damit tun darfst.',
		text: 'Der Code ist freie Software unter der MPL 2.0. Name, Logo, Stimme, Motto und Richtlinien gehören nicht zu dieser Lizenz: Sie gehören ihrem Urheber, alle Rechte vorbehalten. Für die Dateien tokens.css und tokens.json gilt dagegen die Lizenz des Codes.',
		may: {
			title: 'Ohne zu fragen',
			items: [
				`${NAME} so, wie es hier veröffentlicht ist, mit Name und Logo kostenlos nutzen und weitergeben.`,
				'Es für eine Distribution oder einen Store paketieren, mit den Änderungen, die dafür nötig sind.',
				`Darüber schreiben, es unterrichten, es zeigen und im Fließtext sagen, dass deine Arbeit „auf ${NAME} basiert“ oder „mit ${NAME} funktioniert“.`
			]
		},
		ask: {
			title: 'Nur mit schriftlicher Erlaubnis',
			items: [
				'Eine veränderte Version unter diesem Namen, unter einem verwechselbaren Namen oder mit diesen Zeichen veröffentlichen. Eine veränderte Version bekommt ihren eigenen Namen, ihr eigenes Icon und ihre eigene Anwendungskennung.',
				`${NAME} oder ein darauf aufbauendes Produkt unter diesem Namen oder mit diesen Zeichen verkaufen.`,
				'Den Eindruck erwecken, dass das Projekt dein Produkt unterstützt oder gutheißt.'
			]
		},
		more: 'Den ganzen Text lesen'
	}
};
