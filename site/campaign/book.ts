/** Checks the test book and lists the lines no report can be tied to yet. */
import { BookError } from '../src/lib/campaign/book.ts';
import { loadBook, loadHardware } from '../src/lib/campaign/load.ts';
import { isLinkable } from '../src/lib/campaign/match.ts';

try {
	const epics = loadBook();
	loadHardware(epics);
	const checks = epics.flatMap((e) => e.checks);
	console.log(`${checks.length} checks in ${epics.length} epics`);
	for (const check of checks.filter((c) => !isLinkable(c))) {
		console.log(`${check.file}:${check.line}: ${check.id} names no command or test, a report has to claim it`);
	}
} catch (error) {
	console.error(error instanceof BookError || error instanceof Error ? error.message : error);
	process.exit(1);
}
