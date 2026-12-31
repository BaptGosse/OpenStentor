/** Gathers the reports of one campaign into a single file for the data branch. */
import { appendFileSync, copyFileSync, existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { basename, dirname, join } from 'node:path';
import { loadBook, loadHardware } from '../src/lib/campaign/load.ts';
import { evaluateBook, tally } from '../src/lib/campaign/match.ts';
import { lostReports, parseCoverage, parseJunit, parseRuns } from '../src/lib/campaign/reports.ts';
import type { Campaign, CoverageLine, Run } from '../src/lib/campaign/types.ts';
import { options } from './args.ts';

const get = options(['static', 'unit', 'e2e', 'coverage', 'commit', 'run-url', 'date', 'out']);
const commit = get('commit')[0];
const out = get('out')[0];
if (!commit || !out) {
	console.error('--commit and --out are required');
	process.exit(2);
}

/** A report that was not produced leaves its lines "not run"; a broken one stops the collection. */
function read<T>(file: string, parse: (source: string) => T, empty: T): T {
	if (!existsSync(file)) {
		console.warn(`${file}: no such report`);
		return empty;
	}
	try {
		return parse(readFileSync(file, 'utf8'));
	} catch (error) {
		throw new Error(`${file}: ${error instanceof Error ? error.message : error}`);
	}
}

const date = get('date')[0] ?? new Date().toISOString();
const id = `${date.slice(0, 16).replace(':', '')}-${commit.slice(0, 7)}`;
const e2eFiles = get('e2e');
const runs: Run[] = [
	...get('static').flatMap((f) => read(f, (s) => parseRuns(s, 'static'), [])),
	// `linux=path/junit.xml`
	...get('unit').flatMap((spec) => {
		const [platform = '', ...path] = spec.split('=');
		return read(path.join('='), (s) => parseJunit(s, platform), []);
	}),
	...e2eFiles.flatMap((f) => read(f, (s) => parseRuns(s, 'e2e'), []))
];
const lost = lostReports(runs);
if (lost.length) {
	console.error(lost.join('\n'));
	process.exit(1);
}
const coverage = get('coverage').flatMap((f) => read<CoverageLine[]>(f, parseCoverage, []));

const epics = loadBook();
const campaign: Campaign = {
	format: 'openstentor-campaign',
	version: 1,
	id,
	date,
	commit,
	runUrl: get('run-url')[0] ?? null,
	runs,
	coverage,
	tally: tally(evaluateBook(epics, [...runs, ...loadHardware(epics)]).values())
};
mkdirSync(join(out, 'campaigns'), { recursive: true });
writeFileSync(join(out, 'campaigns', `${id}.json`), `${JSON.stringify(campaign)}\n`);

const evidence = e2eFiles.flatMap((file) => {
	const names = read(file, (s) => parseRuns(s, 'e2e'), []).flatMap((r) => r.evidence ?? []);
	return names.map((name) => join(dirname(file), basename(name)));
});
if (evidence.length) {
	mkdirSync(join(out, 'evidence', id), { recursive: true });
	for (const file of evidence) copyFileSync(file, join(out, 'evidence', id, basename(file)));
}

const { passed, failed, notRun } = campaign.tally;
const summary = `Campaign ${id}: ${passed} checks passed, ${failed} failed, ${notRun} not run. ${runs.length} tests were run, ${runs.filter((r) => r.outcome === 'failed').length} failed.`;
console.log(summary);
const summaryFile = process.env['GITHUB_STEP_SUMMARY'];
if (summaryFile) appendFileSync(summaryFile, `${summary}\n`);
