import { COMPATIBLE, NAME } from '#lib/brand.ts';
import type { FeaturesCopy } from '../types.ts';

export const FEATURES: FeaturesCopy = {
	title: `${NAME}: Funktionen für den ${COMPATIBLE}`,
	description: `Alle Funktionen des ${COMPATIBLE}: was ${NAME} heute abdeckt, was bisher nur in Tests funktioniert und was der Konsole selbst vorbehalten bleibt.`,
	heading: 'Funktionen',
	lead: `Was die Konsole kann und wo ${NAME} bei jedem Punkt steht. „Simulator“ heißt: Die Funktion läuft mit der eingebauten simulierten Konsole und muss an einer echten erst noch bestätigt werden. „Nur am Gerät“ heißt: Für den Computer gibt es dabei nichts zu tun.`,
	looks: {
		pads: {
			title: 'Forme jeden Sound.',
			text: 'Schneide die Stille weg, blende ein und aus und lege fest, was ein Druck auslöst. Die Pads liegen dort, wo deine Finger sie erwarten, in den Farben der Konsole.',
			alt: 'Die Seite Pads: die acht farbigen Pads einer Bank und der Sound „Applause“ mit seinen Griffen für Schnitt und Blende, seinem Gain und dem, was ein Druck auslöst.'
		},
		mixes: {
			title: 'Bestimme, wer was hört.',
			text: 'Wähle einen Ausgang und stell seinen Mix ein. Eine umrandete Faderkappe folgt ihrem Fader. Eine weiße hat einen eigenen Pegel, nur für diese Ohren.',
			alt: 'Die Seite Mixe: oben die Kopfhörer, die Lautsprecher und die Anrufe, darunter ein Fader für jede Quelle, die der erste Kopfhörer hört.'
		},
		recordings: {
			title: 'Sieh, dass die Aufnahme läuft.',
			text: 'Die Zeit, groß in einem Ring, der die Sekunden zählt, und die Stunden, die noch auf die Karte passen. Hak die gewünschten Aufnahmen an und kopiere sie.',
			alt: 'Die Seite Aufnahmen, während die Konsole aufnimmt: ein roter Ring um die Zeit, mit Stopp und Marker, und die Liste der Aufnahmen auf der Karte.'
		},
		cuts: {
			title: 'Nimm heraus, was danebenging.',
			text: 'Hör dir deine Kopie an, schneide den Anfang, das Ende oder eine Stelle heraus und exportiere sie in der Lautstärke, die Podcasts verlangen. Die Kopie selbst ändert sich nie.',
			alt: 'Eine Folge auf der Seite Aufnahmen: ihre Wellenform in Farben, mit den Markern, den schon geschnittenen Stellen und einer, die gleich wegfällt.'
		},
		computer: {
			title: 'Lege jede Anwendung auf einen Fader.',
			text: 'Zieh die Musik, das Spiel oder den Anruf auf den Fader deiner Wahl. Jede Anwendung behält ihre eigene Lautstärke. Für Linux, mit PipeWire.',
			alt: 'Die Seite Computer: ein Streifen für jeden Fader, mit den Anwendungen, die dort spielen, und der Lautstärke jeder einzelnen.'
		},
		shows: {
			title: 'Sieh dir eine Show an, bevor du sie zurückholst.',
			text: 'Jede Show wird so gezeichnet, wie die Konsole dann eingestellt wäre. Vergleiche sie mit dem, was du jetzt hast, und stell sie dann wieder her.',
			alt: 'Die Seite Shows: zwei gespeicherte Shows und eine Zeichnung der Konsole, so wie „Solo“ sie einstellen würde.'
		}
	},
	today: 'Was heute funktioniert',
	point: 'Punkt für Punkt',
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
