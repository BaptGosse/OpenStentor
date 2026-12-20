import { COMPATIBLE, NAME } from '#lib/brand.ts';
import type { FeaturesCopy } from '../types.ts';

export const FEATURES: FeaturesCopy = {
	title: `${NAME}: Funktionen für den ${COMPATIBLE}`,
	description: `Die Funktionen des ${COMPATIBLE}: was in ${NAME} unter Linux heute funktioniert, was noch getestet wird und was nur an der Konsole geht.`,
	heading: 'Funktionen',
	lead: `Ein paar Seiten der Anwendung, dann die Liste von allem, was die Konsole kann, und wie viel davon ${NAME} abdeckt. „Simulator“ heißt: Die Funktion läuft mit der eingebauten simulierten Konsole und muss an einer echten erst noch bestätigt werden. „Nur am Gerät“ heißt: Für den Computer gibt es dabei nichts zu tun.`,
	looks: {
		pads: {
			title: 'Die Sounds der Pads',
			text: 'Du kannst die Stille wegschneiden, eine Blende an den Anfang oder ans Ende setzen, den Gain ändern und festlegen, was beim Drücken passiert. Die Pads liegen wie an der Konsole, in ihren eigenen Farben.',
			alt: 'Die Seite Pads: die acht farbigen Pads einer Bank und der Sound „Applause“ mit seinen Griffen für Schnitt und Blende, seinem Gain und dem, was ein Druck auslöst.'
		},
		mixes: {
			title: 'Ein Mix pro Ausgang',
			text: 'Wähle Kopfhörer, Lautsprecher oder einen Anruf und stell ein, wie laut dort was zu hören ist. Ist die Faderkappe nur umrandet, folgt die Quelle ihrem Fader. Ist sie weiß, hat sie in diesem Mix einen eigenen Pegel.',
			alt: 'Die Seite Mixe: oben die Kopfhörer, die Lautsprecher und die Anrufe, darunter ein Fader für jede Quelle, die der erste Kopfhörer hört.'
		},
		recordings: {
			title: 'Aufnahme',
			text: 'Während die Konsole aufnimmt, steht die Zeit groß auf dem Bildschirm, dazu die Stunden, die auf der Karte noch frei sind. Daneben liegt die Liste der Aufnahmen: Hak an, was du auf den Computer kopieren willst.',
			alt: 'Die Seite Aufnahmen, während die Konsole aufnimmt: ein roter Ring um die Zeit, mit Stopp und Marker, und die Liste der Aufnahmen auf der Karte.'
		},
		cuts: {
			title: 'Eine Aufnahme schneiden',
			text: 'Hör dir deine Kopie an, schneide den Anfang, das Ende oder eine Stelle heraus und exportiere das Ergebnis in der Lautstärke, die Podcast-Plattformen verlangen. Die Schnitte gelten nur für den Export, die ganze Kopie bleibt dir erhalten.',
			alt: 'Eine Folge auf der Seite Aufnahmen: ihre Wellenform in Farben, mit den Markern, den schon geschnittenen Stellen und einer, die gleich wegfällt.'
		},
		computer: {
			title: 'Eine Anwendung pro Fader',
			text: 'Zieh die Musik oder das Spiel auf den Fader, den du willst. Jede Anwendung behält außerdem ihre eigene Lautstärke. Das geht nur unter Linux, mit PipeWire.',
			alt: 'Die Seite Computer: ein Streifen für jeden Fader, mit den Anwendungen, die dort spielen, und der Lautstärke jeder einzelnen.'
		},
		shows: {
			title: 'Gespeicherte Shows',
			text: 'Eine Show erscheint als Zeichnung der Konsole, mit ihren Fadern an Ort und Stelle und ihren Pads in Farbe. Du kannst sie mit den aktuellen Einstellungen vergleichen, bevor du sie wiederherstellst.',
			alt: 'Die Seite Shows: zwei gespeicherte Shows und eine Zeichnung der Konsole, so wie „Solo“ sie einstellen würde.'
		}
	},
	today: 'Was heute funktioniert',
	point: 'Die ganze Liste',
	state: 'Stand',
	all: 'Alle',
	states: { available: 'Verfügbar', partial: 'Teilweise', planned: 'Geplant', 'out-of-scope': 'Nicht vorgesehen', 'console-only': 'Nur am Gerät' },
	search: 'Funktionen durchsuchen',
	shown: { one: '{count} Funktion angezeigt', other: '{count} Funktionen angezeigt' },
	feature: 'Funktion',
	stateIn: `Stand in ${NAME}`,
	notes: 'Hinweise',
	simulator: 'Simulator',
	where: {
		console: 'Nur am Gerät',
		app: 'Nur in der offiziellen App',
		both: 'Am Gerät und in der offiziellen App',
		none: 'In keinem offiziellen Werkzeug',
		tree: 'Nur im Zustand des Geräts',
		article: 'Hilfeartikel'
	},
	since: {
		launch: 'seit dem Start',
		firmware: 'ab Firmware {version}',
		app: 'ab App {version}',
		duo: 'seit dem Start des Duo',
		beta: 'Beta',
		persistent: 'dauerhaft',
		moreControl: 'mehr Kontrolle ab {version}',
		final: 'endgültig in {version}'
	},
	nothing: 'Keine Funktion passt. Nimm ein Wort heraus oder wähle „Alle“.',
	leftOut: 'Bewusst ausgelassen'
};
