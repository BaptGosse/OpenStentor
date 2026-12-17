import { COMPATIBLE, NAME } from '#lib/brand.ts';
import type { TestsCopy } from '../types.ts';

export const TESTS: TestsCopy = {
	title: `Tests en resultaten van ${NAME}`,
	description: `Elke controle die voor ${NAME} gepland is, met het resultaat van de laatste testcampagne op een gesimuleerde console en op echte hardware.`,
	heading: 'Tests',
	none: { one: '{count} controle is geschreven en geen enkele is al uitgevoerd.', other: '{count} controles zijn geschreven en geen enkele is al uitgevoerd.' },
	overall: { one: '{passed} van {count} controle is geslaagd, {failed} mislukt en {notRun} nog niet uitgevoerd.', other: '{passed} van {count} controles zijn geslaagd, {failed} mislukt en {notRun} nog niet uitgevoerd.' },
	last: 'Laatste campagne op {date}, commit {commit}.',
	log: 'Volledig logboek',
	areas: {
		'01': 'Elke waarde van de console kennen',
		'02': 'Een verbinding die nooit wegvalt',
		'03': 'Ontwerpsysteem en app-kader',
		'04': 'Consolepagina',
		'05': 'Ingangen en microfoons',
		'06': 'Stemverwerking',
		'07': 'Pads en soundboard',
		'08': 'Opnames',
		'09': 'Shows en back-ups',
		'10': 'Mixen, routing en monitoring',
		'11': 'Instellingen van de console, netwerk en gesprekken',
		'12': 'Computergeluid integreren',
		'13': 'Automatisering en afstandsbediening',
		'14': 'Linux-pakketten',
		'15': 'Elk systeem, elke processor',
		'16': 'Talen van de app',
		'19': 'Website en testresultaten',
		'20': 'RØDECaster Duo',
		'21': 'Twee consoles tegelijk'
	},
	area: 'Onderdeel',
	table: 'Controles per onderdeel en soort',
	kinds: { static: 'Statisch', unit: 'Unit', e2e: 'End-to-end', hardware: 'Hardware' },
	states: { passed: 'Geslaagd', failed: 'Mislukt', 'not-run': 'Nog niet uitgevoerd' },
	count: { passed: '{count} geslaagd', failed: '{count} mislukt', 'not-run': '{count} nog niet uitgevoerd' },
	key: 'Legenda',
	noCheck: 'Geen controle',
	total: 'Totaal',
	ofTotal: '{passed} van {total}',
	book: 'Testboek',
	byKind: 'Alle onderdelen',
	campaigns: {
		title: 'Geautomatiseerde campagnes',
		date: 'Datum',
		commit: 'Commit',
		passed: 'Geslaagd',
		failed: 'Mislukt',
		notRun: 'Niet uitgevoerd',
		share: 'Verdeling',
		empty: 'De eerste campagne verschijnt hier met haar aantallen en een link naar het logboek.'
	},
	hardware: {
		title: `Sessies op een echte ${COMPATIBLE}`,
		text: 'Een sessie is iemand aan een echte console, die de handelingen uit het testboek volgt en van elke handeling het resultaat opschrijft.',
		date: 'Datum',
		console: 'Console',
		firmware: 'Firmware',
		passed: 'Geslaagd',
		failed: 'Mislukt',
		skipped: 'Overgeslagen',
		empty: 'Er is nog geen sessie op een echte console vastgelegd.'
	},
	coverage: {
		title: 'Dekking',
		crate: 'Crate',
		lines: 'Regels die de tests uitvoeren',
		of: '{percent} % van {total}',
		empty: 'Gemeten met de unittests, dus er is nog geen cijfer.'
	}
};
