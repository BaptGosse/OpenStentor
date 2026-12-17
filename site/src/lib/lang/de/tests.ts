import { COMPATIBLE, NAME } from '#lib/brand.ts';
import type { TestsCopy } from '../types.ts';

export const TESTS: TestsCopy = {
	title: `Tests und Ergebnisse von ${NAME}`,
	description: `Jede für ${NAME} geplante Prüfung, mit dem Ergebnis der letzten Testkampagne an einem simulierten Gerät und an echter Hardware.`,
	heading: 'Tests',
	none: { one: '{count} Prüfung ist geschrieben, und noch keine wurde ausgeführt.', other: '{count} Prüfungen sind geschrieben, und noch keine wurde ausgeführt.' },
	overall: { one: '{passed} von {count} Prüfung bestanden, {failed} fehlgeschlagen und {notRun} noch nicht ausgeführt.', other: '{passed} von {count} Prüfungen bestanden, {failed} fehlgeschlagen und {notRun} noch nicht ausgeführt.' },
	last: 'Letzte Kampagne am {date}, Commit {commit}.',
	log: 'Vollständiges Protokoll',
	areas: {
		'01': 'Jeden Wert des Geräts kennen',
		'02': 'Eine Verbindung, die nie abreißt',
		'03': 'Designsystem und Rahmen der App',
		'04': 'Konsolenseite',
		'05': 'Eingänge und Mikrofone',
		'06': 'Stimmbearbeitung',
		'07': 'Pads und Soundboard',
		'08': 'Aufnahmen',
		'09': 'Shows und Sicherungen',
		'10': 'Mixes, Routing und Monitoring',
		'11': 'Geräteeinstellungen, Netzwerk und Anrufe',
		'12': 'Einbindung des Computer-Audios',
		'13': 'Automatisierung und Fernsteuerung',
		'14': 'Linux-Pakete',
		'15': 'Jedes System, jeder Prozessor',
		'16': 'Sprachen der Anwendung',
		'19': 'Website und Testergebnisse',
		'20': 'RØDECaster Duo',
		'21': 'Zwei Geräte gleichzeitig'
	},
	area: 'Bereich',
	table: 'Prüfungen nach Bereich und Art',
	kinds: { static: 'Statisch', unit: 'Unit', e2e: 'Ende zu Ende', hardware: 'Hardware' },
	states: { passed: 'Bestanden', failed: 'Fehlgeschlagen', 'not-run': 'Noch nicht ausgeführt' },
	count: { passed: '{count} bestanden', failed: '{count} fehlgeschlagen', 'not-run': '{count} noch nicht ausgeführt' },
	key: 'Legende',
	noCheck: 'Keine Prüfung',
	total: 'Gesamt',
	ofTotal: '{passed} von {total}',
	book: 'Testbuch',
	byKind: 'Alle Bereiche',
	campaigns: {
		title: 'Automatische Kampagnen',
		date: 'Datum',
		commit: 'Commit',
		passed: 'Bestanden',
		failed: 'Fehlgeschlagen',
		notRun: 'Nicht ausgeführt',
		share: 'Anteil',
		empty: 'Die erste Kampagne wird hier mit ihren Zahlen und einem Link zu ihrem Protokoll aufgeführt.'
	},
	hardware: {
		title: `Sitzungen an einem echten ${COMPATIBLE}`,
		text: 'Eine Sitzung ist eine Person an einem echten Gerät, die den Handgriffen des Testbuchs folgt und das Ergebnis jedes einzelnen festhält.',
		date: 'Datum',
		console: 'Gerät',
		firmware: 'Firmware',
		passed: 'Bestanden',
		failed: 'Fehlgeschlagen',
		skipped: 'Übersprungen',
		empty: 'Bisher ist keine Sitzung an einem echten Gerät eingetragen.'
	},
	coverage: {
		title: 'Abdeckung',
		crate: 'Crate',
		lines: 'Von den Tests ausgeführte Zeilen',
		of: '{percent} % von {total}',
		empty: 'Gemessen mit den Unit-Tests, daher gibt es noch keine Zahl.'
	}
};
