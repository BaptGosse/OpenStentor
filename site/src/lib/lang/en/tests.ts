import { COMPATIBLE, NAME } from '#lib/brand.ts';
import type { TestsCopy } from '../types.ts';

export const TESTS: TestsCopy = {
	title: `${NAME} tests and results`,
	description: `Every check planned for ${NAME}, with the result of the last test campaign on a simulated console and on real hardware.`,
	heading: 'Tests',
	none: { one: '{count} check is written and none has been run yet.', other: '{count} checks are written and none has been run yet.' },
	overall: {
		one: '{passed} of {count} check passed, {failed} failed and {notRun} has not been run.',
		other: '{passed} of {count} checks passed, {failed} failed and {notRun} have not been run.'
	},
	last: 'Last campaign on {date}, commit {commit}.',
	log: 'Full log',
	areas: {
		'01': 'Values of the console',
		'02': 'Connection to the console',
		'03': 'Design system and shell',
		'04': 'Console page',
		'05': 'Inputs and microphones',
		'06': 'Voice processing',
		'07': 'Pads and soundboard',
		'08': 'Recordings',
		'09': 'Shows and backups',
		'10': 'Mixes, routing and monitoring',
		'11': 'Console settings, network and calls',
		'12': 'Computer audio integration',
		'13': 'Automation and remote control',
		'14': 'Linux packages',
		'15': 'Systems and processors',
		'16': 'Languages of the application',
		'17': 'Quality and performance',
		'19': 'Website and test results',
		'20': 'RØDECaster Duo',
		'21': 'Two consoles at the same time',
		'22': 'Remote control from a phone',
		'45': 'OBS, the console as a video switcher',
		'49': 'Streaming to a radio',
		'50': 'Local network, listen and intercom',
		'51': 'Companion module for Stream Deck',
		'52': 'The Broadcast and OBS pages',
		'53': 'Compositions'
	},
	area: 'Area',
	table: 'Checks by area and kind',
	kinds: { static: 'Static', unit: 'Unit', e2e: 'End to end', hardware: 'Hardware' },
	states: { passed: 'Passed', failed: 'Failed', 'not-run': 'Not run yet' },
	count: { passed: '{count} passed', failed: '{count} failed', 'not-run': '{count} not run yet' },
	key: 'Key',
	noCheck: 'No check',
	total: 'Total',
	ofTotal: '{passed} of {total}',
	book: 'Test book',
	byKind: 'All areas',
	campaigns: {
		title: 'Automated campaigns',
		date: 'Date',
		commit: 'Commit',
		passed: 'Passed',
		failed: 'Failed',
		notRun: 'Not run',
		share: 'Share',
		empty: 'No campaign so far. The first one will be added here, with a link to its log.'
	},
	hardware: {
		title: `Sessions on a real ${COMPATIBLE}`,
		text: 'During a session, someone goes through the test book with a real console and writes down the result of each step.',
		date: 'Date',
		console: 'Console',
		firmware: 'Firmware',
		passed: 'Passed',
		failed: 'Failed',
		skipped: 'Skipped',
		empty: 'No session on a real console is recorded yet.'
	},
	coverage: {
		title: 'Coverage',
		crate: 'Crate',
		lines: 'Lines run by the tests',
		of: '{percent} % of {total}',
		empty: 'Coverage is measured while the unit tests run, and there is no figure yet.'
	}
};
