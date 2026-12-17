import { COMPATIBLE, NAME } from '#lib/brand.ts';
import type { TestsCopy } from '../types.ts';

export const TESTS: TestsCopy = {
	title: `Tests og resultater for ${NAME}`,
	description: `Hver kontrol, der er planlagt for ${NAME}, med resultatet af den seneste testkampagne på en simuleret konsol og på rigtigt hardware.`,
	heading: 'Tests',
	none: { one: '{count} kontrol er skrevet, og ingen er kørt endnu.', other: '{count} kontroller er skrevet, og ingen er kørt endnu.' },
	overall: { one: '{passed} af {count} kontrol er bestået, {failed} er faldet igennem, og {notRun} er ikke kørt endnu.', other: '{passed} af {count} kontroller er bestået, {failed} er faldet igennem, og {notRun} er ikke kørt endnu.' },
	last: 'Seneste kampagne den {date}, commit {commit}.',
	log: 'Hele loggen',
	areas: {
		'01': 'Kend alle konsollens værdier',
		'02': 'En forbindelse, der aldrig knækker',
		'03': 'Designsystem og appens ramme',
		'04': 'Konsolsiden',
		'05': 'Indgange og mikrofoner',
		'06': 'Stemmebehandling',
		'07': 'Pads og soundboard',
		'08': 'Optagelser',
		'09': 'Shows og sikkerhedskopier',
		'10': 'Mixes, routing og aflytning',
		'11': 'Konsollens indstillinger, netværk og opkald',
		'12': 'Computerlyd',
		'13': 'Automatisering og fjernstyring',
		'14': 'Linux-pakker',
		'15': 'Alle systemer, alle processorer',
		'16': 'Programmets sprog',
		'19': 'Websted og testresultater',
		'20': 'RØDECaster Duo',
		'21': 'To konsoller på samme tid'
	},
	area: 'Område',
	table: 'Kontroller efter område og art',
	kinds: { static: 'Statisk', unit: 'Enhed', e2e: 'Ende til ende', hardware: 'Hardware' },
	states: { passed: 'Bestået', failed: 'Fejlet', 'not-run': 'Ikke kørt endnu' },
	count: { passed: '{count} bestået', failed: '{count} fejlet', 'not-run': '{count} ikke kørt endnu' },
	key: 'Forklaring',
	noCheck: 'Ingen kontrol',
	total: 'I alt',
	ofTotal: '{passed} af {total}',
	book: 'Testbog',
	byKind: 'Alle områder',
	campaigns: {
		title: 'Automatiske kampagner',
		date: 'Dato',
		commit: 'Commit',
		passed: 'Bestået',
		failed: 'Fejlet',
		notRun: 'Ikke kørt',
		share: 'Fordeling',
		empty: 'Den første kampagne vises her med sine tal og et link til sin log.'
	},
	hardware: {
		title: `Sessioner på en rigtig ${COMPATIBLE}`,
		text: 'En session er en person ved en rigtig konsol, der følger håndgrebene i testbogen og skriver resultatet af hvert enkelt ned.',
		date: 'Dato',
		console: 'Konsol',
		firmware: 'Firmware',
		passed: 'Bestået',
		failed: 'Fejlet',
		skipped: 'Sprunget over',
		empty: 'Der er endnu ingen session på en rigtig konsol.'
	},
	coverage: {
		title: 'Dækning',
		crate: 'Crate',
		lines: 'Linjer, som testene kører',
		of: '{percent} % af {total}',
		empty: 'Målt med enhedstestene, så der er endnu intet tal.'
	}
};
