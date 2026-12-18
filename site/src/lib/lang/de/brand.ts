import { NAME } from '#lib/brand.ts';
import type { BrandCopy } from '../types.ts';

export const BRAND: BrandCopy = {
	title: `Logo und Gestaltung von ${NAME}`,
	description: `Wie das Logo von ${NAME} entstand, von der ersten Skizze bis zu den fünfzig Balken der Stimme. Mit allen Dateien: SVG, PNG, Farben und Richtlinien.`,
	heading: 'Logo und\nMarkenpaket',
	lead: `Das Logo ist ein Drehregler mit Klangbalken drumherum. An einer Konsole drehst du an einem Regler und hörst das Ergebnis, und ${NAME} lässt dich dasselbe am Computer tun.`,
	kit: 'Paket herunterladen',
	choose: 'Einzelne Datei wählen',
	steps: {
		knob: {
			title: 'Die erste Zeichnung',
			text: 'Es war ein schwarzer Drehregler mit weißem Zeiger in einem Ring, der dort offen blieb, wo der Zeiger hinzeigt. Jede spätere Zeichnung hat diese Öffnung behalten, als Erinnerung daran, dass der Code offen ist.'
		},
		colours: {
			title: 'Die Farben der Pads',
			text: 'Eine andere Skizze zeigte acht Pads, jedes in einer eigenen Farbe. Der Drehregler übernahm ihre Farben, und sein Ring wurde in Stücke geteilt.'
		},
		sound: {
			title: 'Die Klangbalken',
			text: 'Es gab auch einen Ring aus Balken, der für den Klang stand, mit nichts in der Mitte. Der Drehregler kam in die Mitte, und die Balken ersetzten seinen Ring.'
		},
		bars: {
			title: 'Dreizehn Balken',
			text: 'Dreizehn ist die Zahl der Töne einer Oktave, von einem C bis zum nächsten: zwölf Halbtöne, dann noch einmal der erste Ton, eine Oktave höher. Der Ring folgt dieser Oktave. Sein erster und sein letzter Balken sind gleich lang, wie die beiden Cs. Der längste ist doppelt so lang wie der kürzeste, so wie ein Ton eine Oktave höher doppelt so schnell schwingt. Die Farben der Pads gehen einmal um den Farbkreis, von Orange bis Rot, und die Öffnung folgt dem Zeiger, 45° nach rechts oben.'
		},
		voice: {
			title: 'Die Stimme',
			text: 'Das ist der Ring, flach ausgerollt, mit fünfzig Balken. Die Zahl stammt aus der Ilias, wo Stentor, der Herold der Griechen, so laut ruft wie fünfzig Männer zusammen. Die Software ist nach ihm benannt, mit „Open“ davor, weil der Code offen ist und alle mitmachen können.'
		}
	},
	colours: {
		title: 'Farben',
		lead: 'Weiß, Hellgrau und Tinte füllen neun Zehntel der Fläche. Kräftige Farben gehören zu Dingen, die klingen, die leuchten und die du berühren kannst.',
		text: 'Der erste Entwurf der Oberfläche sah aus wie viele dunkle Audio-Apps, mit fast schwarzem Grund, einem violetten Akzent und abgerundeten Karten. Nichts daran erinnerte an ein Mischpult. Deshalb ersetzten die Farben der Kanäle den Akzent, und Violett steht jetzt nur noch für die wichtigste Schaltfläche und die Links.',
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
		title: 'Die Schrift',
		text: 'Radio Canada wurde für die Bildschirme eines öffentlichen Rundfunks gezeichnet. Ihre Buchstaben haben offene Formen, und sie kennt alle französischen Akzente. Weil ihre Ziffern alle gleich breit sind, können eine Uhr oder ein Pegel laufen, ohne dass der Text wackelt.',
		others: 'Russisch und Chinesisch hat sie nicht. In diesen beiden Sprachen nutzt die Website zusätzlich Onest und Noto Sans SC.',
		licence: 'Sie ist frei, unter der [SIL Open Font License](https://openfontlicense.org/). Du bekommst sie bei [Google Fonts](https://fonts.google.com/specimen/Radio+Canada) oder in [ihrem Repository](https://github.com/cbcrc/radiocanadafonts).'
	},
	files: {
		title: 'Dateien zum Herunterladen',
		text: 'Die SVG-Dateien bleiben in jeder Größe scharf, und die PNG-Dateien haben einen transparenten Hintergrund.',
		light: 'Heller Grund',
		dark: 'Dunkler Grund',
		everything: { name: 'Das ganze Paket', use: 'Die Logos als SVG und PNG, die Farben und die Richtlinien auf Englisch und Französisch.' },
		guidelines: { name: 'Die Gestaltungsrichtlinien', fr: 'Auf Französisch', en: 'Auf Englisch' },
		tokens: 'Farben, Größen und Zeiten für deinen Code',
		again: 'Noch einmal abspielen',
		items: {
			horizontal: { name: 'Logo, waagerecht', use: 'Nimm zuerst dieses, wenn Platz für den Namen ist.' },
			stacked: { name: 'Logo, gestapelt', use: 'Plakate, Aufkleber, quadratische Formate.' },
			mark: { name: 'Nur das Zeichen', use: 'Icon, Avatar, Favicon. Ab 40 px.' },
			small: { name: 'Das Zeichen in klein', use: 'Unter 40 px eine eigene Zeichnung: neun dickere Balken.' },
			oneColour: { name: 'Einfarbig', use: 'Gravur, Stempel, einfarbiger Druck.' },
			greyscale: { name: 'Logo in Graustufen', use: 'Druck in Schwarz-Weiß, ein Dokument oder eine Zeitung ohne Farbe. Jeder Balken behält seinen eigenen Grauton.' },
			greyMark: { name: 'Zeichen in Graustufen', use: 'Das Zeichen allein, für dieselben Zwecke, ab 40 px.' },
			animated: { name: 'Das bewegte Zeichen', use: 'Für den Start einer Anwendung oder eines Videos, 1,2 s lang.' },
			voice: { name: 'Die Stimme', use: 'Nutze sie ganz und ohne sie zu strecken, mit den Balken in dieser Reihenfolge. Sie ersetzt nicht das Logo.' }
		}
	},
	rules: {
		title: 'So setzt du es ein',
		space: { title: 'Freiraum', text: 'Lass auf jeder Seite mindestens einen Radius des Drehreglers frei.' },
		size: { title: 'Kleinste Größe', text: 'Waagerechtes Logo: 120 px oder 30 mm breit. Zeichen: 16 px oder 5 mm.' },
		name: { title: 'Der Name', text: `${NAME}, ein Wort, zwei Großbuchstaben. Nie „Open Stentor“, „OPENSTENTOR“ oder „OS“.` },
		never: {
			title: 'Was du vermeiden solltest',
			items: { recolour: 'Die Farben ändern', tilt: 'Es kippen', stretch: 'Es verzerren', shadow: 'Einen Schatten geben', close: 'Den Kreis schließen', busy: 'Auf unruhigen Grund setzen' }
		}
	},
	rights: {
		title: 'Was du damit tun darfst',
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
		more: 'Den ganzen Text lesen',
		licence: 'Die Lizenz in einfachen Worten, mit Beispielen'
	}
};
