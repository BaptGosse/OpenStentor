import { NAME } from '#lib/brand.ts';
import type { TourCopy } from '../types.ts';

export const TOUR: TourCopy = {
	title: `Rundgang durch ${NAME}`,
	description: `${NAME} Seite für Seite, in Bildern der Anwendung selbst: Konsole, Kanäle, Pads, Mixe, Aufnahmen, Shows, Computer-Audio, Übertragung und Einstellungen.`,
	heading: 'Rundgang durch die Anwendung',
	lead: 'Das sind die Seiten der Anwendung, wie sie mit der simulierten Konsole aussehen. Jedes Bild folgt Ihrem hellen oder dunklen Design.',
	simple: 'Einfacher Modus',
	advanced: 'Erweiterter Modus',
	advancedNote: 'Der erweiterte Modus zeigt mehr Regler und die Werte, die die Konsole speichert. Er verstellt von selbst nie etwas.',
	pages: {
		console: {
			title: 'Konsole',
			text: 'Die erste Seite zeigt Ihre Konsole, wie sie gerade ist: die sechs Kanäle, ihre Pegel und ihre Tasten. Wählen Sie einen Kanal, um ihn einzustellen.',
			alt: 'Die Seite Konsole: eine Zeichnung der Konsole mit Fadern, Pegeln und Tasten.'
		},
		channels: {
			title: 'Kanäle',
			text: 'Wählen Sie die Quelle, das Mikrofon und die Stimmbearbeitung und beobachten Sie den Pegel, während Sie sprechen. Die Seite warnt Sie, wenn ein Kanal übersteuert oder einem Kondensatormikrofon die 48 V fehlen.',
			alt: 'Die Seite Kanäle: der Gain-Regler mit seinem Pegelring, die Quelle, das Mikrofon und die Stimmbearbeitung.'
		},
		pads: {
			title: 'Pads',
			text: 'Die Pads liegen so wie auf der Konsole, mit ihren Farben. Wählen Sie eines, um seinen Klang zu kürzen, den Gain einzustellen und festzulegen, was ein Druck auslöst.',
			alt: 'Die Seite Pads: die acht farbigen Pads einer Bank und die Einstellungen des Klangs eines davon.'
		},
		mixes: {
			title: 'Mixe',
			text: 'Wähle einen Ausgang: Kopfhörer, Lautsprecher, den Computer oder einen Anruf. Eine graue Zeile unter dem Titel sagt, wer ihn hört und was sein Modus bedeutet. Hebe oder senke, was er hört; eine Quelle kann ihrem Fader folgen oder in diesem Mix einen eigenen Pegel haben.',
			alt: 'Die Seite Mixe: oben die Ausgänge, eine Zeile, die sagt, wer den gewählten hört, und ein Fader für jede Quelle.'
		},
		recordings: {
			title: 'Aufnahmen',
			text: 'Sieh dir die Aufnahmen auf der Karte an, kopiere die angekreuzten auf den Computer und höre eine Kopie mit „Auf diesem Computer anhören“. Während die Konsole aufnimmt, steht die Zeit groß da, mit dem, was auf der Karte übrig ist.',
			alt: 'Die Seite Aufnahmen: die Liste der Aufnahmen auf der Karte und die Bedienelemente zum Kopieren.'
		},
		shows: {
			title: 'Shows',
			text: 'Eine Show ist eine gespeicherte Einstellung der Konsole. Vergleichen Sie sie mit den aktuellen Einstellungen, bevor Sie sie wiederherstellen.',
			alt: 'Die Seite Shows: die gespeicherten Shows und eine Zeichnung der Konsole, wie eine davon sie einstellen würde.'
		},
		computer: {
			title: 'Computer-Audio',
			text: 'Vier Reiter. Wiedergabe: Jeder Kanal der Konsole ist ein Band, und jede Anwendung eine Zeile mit Lautstärke und Stummtaste; ziehe eine Zeile in ein anderes Band. Virtuelle Kanäle: ein Mikrofon aus deinen Kanälen, gesäubert für Discord oder OBS. Mikrofone und Prüfungen ergänzen es. Die Wiedergabe braucht Linux mit PipeWire.',
			alt: 'Die Seite Computer, Reiter Wiedergabe: ein Band für jeden Kanal der Konsole, mit einer Zeile für jede Anwendung, die darauf spielt.'
		},
		broadcast: {
			title: 'Übertragung',
			text: 'Alles, was die Anwendung verlässt, in vier Reitern: Radio, Lokales Netzwerk, Mixe und Gäste. Die oberste Zeile sagt, was auf Sendung ist, mit einer Taste, die es stoppt. Radio beginnt mit der Taste zum Auf-Sendung-Gehen, dann die Server als Zeilen. Direkt danach wechselt die Seite OBS Szenen über die Pads und startet Kompositionen.',
			alt: 'Die Seite Übertragung, Reiter Radio: die Taste zum Auf-Sendung-Gehen, der Name der Sendung und die Liste der Radioserver.'
		},
		settings: {
			title: 'Einstellungen',
			text: 'Alles zur Konsole und zur Anwendung steht in einer einzigen Liste, mit einer Suche oben. Tippen Sie ein Wort wie „Nacht“, und die passende Einstellung steht zuerst da.',
			alt: 'Die Seite Einstellungen: das Suchfeld, die Liste der Bereiche und der geöffnete Bereich.'
		}
	},
	extras: {
		network: {
			title: 'Lokales Netzwerk',
			text: 'Eine Zeile für jede Art zu hören: ein Schalter, was das Einschalten bewirkt und für wen, der Zustand in Worten, die Adresse und „Adresse kopieren“. Die Einstellungen öffnen sich an Ort und Stelle.',
			alt: 'Der Reiter Lokales Netzwerk mit eingeschalteter erster Zeile: ihre Adresse, die Taste zum Kopieren und ihre darunter geöffneten Einstellungen.'
		},
		desk: {
			title: 'Mixe, auf diesem Computer gemacht',
			text: 'Der Reiter Mixe ist ein Mischpult für diesen Computer: ein Streifen für jeden Kanal der Konsole, mit Taste, Fader, Meter und Stummtaste, und ein Master. Ein Mix kann das sein, was das Radio oder ein Ausgang sendet.',
			alt: 'Der Reiter Mixe von Übertragung: ein Streifen für jeden Kanal der Konsole und der Master-Streifen.'
		},
		deskAdvanced: {
			title: 'Das Pult im erweiterten Modus',
			text: 'Der erweiterte Modus fügt unter jeder Taste ein Panorama und den Limiter hinzu. Unter dem Pult folgen die Effekte eines Kanals, die Verzögerung des Mixes und seine Presets.',
			alt: 'Der Reiter Mixe von Übertragung im erweiterten Modus: das Panorama jedes Kanals und unter dem Pult die Effekte eines Kanals.'
		}
	}
};
