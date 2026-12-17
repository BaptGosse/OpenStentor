import { COMPATIBLE, NAME } from '#lib/brand.ts';
import type { TestsCopy } from '../types.ts';

export const TESTS: TestsCopy = {
	title: `Test e risultati di ${NAME}`,
	description: `Ogni verifica prevista per ${NAME}, con il risultato dell’ultima campagna di test su una console simulata e su hardware vero.`,
	heading: 'Test',
	none: { one: '{count} verifica è scritta e nessuna è stata ancora eseguita.', other: '{count} verifiche sono scritte e nessuna è stata ancora eseguita.' },
	overall: { one: '{passed} verifica su {count} è riuscita, {failed} sono fallite e {notRun} non è stata ancora eseguita.', other: '{passed} verifiche su {count} sono riuscite, {failed} sono fallite e {notRun} non sono state ancora eseguite.' },
	last: 'Ultima campagna il {date}, commit {commit}.',
	log: 'Registro completo',
	areas: {
		'01': 'Conoscere ogni valore della console',
		'02': 'Una connessione che non cade mai',
		'03': 'Sistema di design e struttura dell’app',
		'04': 'Pagina Console',
		'05': 'Ingressi e microfoni',
		'06': 'Elaborazione della voce',
		'07': 'Pad e soundboard',
		'08': 'Registrazioni',
		'09': 'Show e backup',
		'10': 'Mix, instradamento e monitoraggio',
		'11': 'Impostazioni della console, rete e chiamate',
		'12': 'Integrazione dell’audio del computer',
		'13': 'Automazione e controllo remoto',
		'14': 'Pacchetti Linux',
		'15': 'Ogni sistema, ogni processore',
		'16': 'Lingue dell’applicazione',
		'19': 'Sito web e risultati dei test',
		'20': 'RØDECaster Duo',
		'21': 'Due console contemporaneamente'
	},
	area: 'Area',
	table: 'Verifiche per area e per tipo',
	kinds: { static: 'Statica', unit: 'Unitaria', e2e: 'End to end', hardware: 'Hardware' },
	states: { passed: 'Riuscita', failed: 'Fallita', 'not-run': 'Non ancora eseguita' },
	count: { passed: '{count} riuscite', failed: '{count} fallite', 'not-run': '{count} non ancora eseguite' },
	key: 'Legenda',
	noCheck: 'Nessuna verifica',
	total: 'Totale',
	ofTotal: '{passed} su {total}',
	book: 'Libro dei test',
	byKind: 'Tutte le aree',
	campaigns: {
		title: 'Campagne automatiche',
		date: 'Data',
		commit: 'Commit',
		passed: 'Riuscite',
		failed: 'Fallite',
		notRun: 'Non eseguite',
		share: 'Ripartizione',
		empty: 'La prima campagna comparirà qui con i suoi numeri e un link al suo registro.'
	},
	hardware: {
		title: `Sessioni su un vero ${COMPATIBLE}`,
		text: 'Una sessione è una persona davanti a una console vera, che segue le manovre del libro dei test e annota il risultato di ciascuna.',
		date: 'Data',
		console: 'Console',
		firmware: 'Firmware',
		passed: 'Riuscite',
		failed: 'Fallite',
		skipped: 'Saltate',
		empty: 'Nessuna sessione su una console vera è ancora registrata.'
	},
	coverage: {
		title: 'Copertura',
		crate: 'Crate',
		lines: 'Righe eseguite dai test',
		of: '{percent} % di {total}',
		empty: 'Misurata con i test unitari, quindi non c’è ancora una cifra.'
	}
};
