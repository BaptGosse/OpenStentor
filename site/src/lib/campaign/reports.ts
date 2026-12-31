import { XMLParser } from 'fast-xml-parser';
import { parse as parseYaml } from 'yaml';
import type { CoverageLine, Outcome, Run } from './types.ts';

type Json = Record<string, unknown>;

const isObject = (v: unknown): v is Json => typeof v === 'object' && v !== null && !Array.isArray(v);
const text = (v: unknown) => (typeof v === 'string' || typeof v === 'number' ? String(v) : '');
const MESSAGE_LIMIT = 6000;

function list(v: unknown): Json[] {
	const items = Array.isArray(v) ? v : v === undefined || v === '' ? [] : [v];
	return items.map((item) => (isObject(item) ? item : { '#text': text(item) }));
}

/** Reads the JUnit report of cargo-nextest, Bun or Vitest. Bun puts a suite in a suite: the outer one names the file. */
export function parseJunit(xml: string, platform?: string): Run[] {
	const parser = new XMLParser({ ignoreAttributes: false, attributeNamePrefix: '@', parseAttributeValue: false, parseTagValue: false });
	const root: unknown = parser.parse(xml);
	const suites = isObject(root) ? root['testsuites'] : undefined;
	if (!isObject(suites)) throw new Error('this is not a JUnit report: no <testsuites> element');
	const read = (suite: Json, name: string): Run[] => [
		...list(suite['testcase']).map((test): Run => {
			const problem = list(test['failure'] ?? test['error'])[0];
			const skipped = test['skipped'] !== undefined;
			const outcome: Outcome = problem ? 'failed' : skipped ? 'skipped' : 'passed';
			const seconds = Number(text(test['@time']));
			const run: Run = {
				kind: 'unit',
				suite: name,
				name: text(test['@name']),
				outcome,
				ms: Number.isFinite(seconds) ? Math.round(seconds * 1000) : null
			};
			if (problem) {
				run.message = [text(problem['@message']), text(problem['#text'])].filter(Boolean).join('\n').slice(0, MESSAGE_LIMIT);
			}
			if (platform) run.platform = platform;
			return run;
		}),
		...list(suite['testsuite']).flatMap((inner) => read(inner, name))
	];
	return list(suites['testsuite']).flatMap((suite) => read(suite, text(suite['@name'])));
}

/** Every system that sends a report tests the same packages: one that is missing is a report that got lost. */
export function lostReports(runs: Run[]): string[] {
	const packages = (of: Run[]) => new Set(of.map((r) => r.suite.split('::')[0] ?? ''));
	const unit = runs.filter((r) => r.kind === 'unit' && r.platform);
	const all = packages(unit);
	return [...new Set(unit.map((r) => r.platform ?? ''))].flatMap((platform) => {
		const own = packages(unit.filter((r) => r.platform === platform));
		return [...all].filter((name) => !own.has(name)).map((name) => `${platform}: no result of ${name}`);
	});
}

const OUTCOMES: readonly string[] = ['passed', 'failed', 'skipped'];

/** Reads the report of the static and e2e runners: `{ "runs": Run[] }`. */
export function parseRuns(source: string, kind: 'static' | 'e2e'): Run[] {
	const root: unknown = JSON.parse(source);
	if (!isObject(root) || !Array.isArray(root['runs'])) throw new Error('the report has no "runs" list');
	return root['runs'].map((item: unknown, i) => {
		if (!isObject(item) || item['kind'] !== kind || !OUTCOMES.includes(text(item['outcome'])) || !text(item['name'])) {
			throw new Error(`run ${i + 1} is not a valid ${kind} run`);
		}
		return item as unknown as Run;
	});
}

/** Reads `cargo llvm-cov --json --summary-only`, grouped by crate. */
export function parseCoverage(source: string): CoverageLine[] {
	const root: unknown = JSON.parse(source);
	const data = isObject(root) ? list(root['data'])[0] : undefined;
	if (!data) throw new Error('this is not a cargo-llvm-cov report: no "data" list');
	const groups = new Map<string, CoverageLine>();
	for (const file of list(data['files'])) {
		const name = /(?:^|\/)((?:crates\/[^/]+)|app)\/src\//.exec(text(file['filename']))?.[1];
		const summary = isObject(file['summary']) ? file['summary'] : {};
		const lines = isObject(summary['lines']) ? summary['lines'] : {};
		if (!name) continue;
		const group = groups.get(name) ?? { name, covered: 0, total: 0 };
		group.covered += Number(lines['covered'] ?? 0);
		group.total += Number(lines['count'] ?? 0);
		groups.set(name, group);
	}
	return [...groups.values()].sort((a, b) => a.name.localeCompare(b.name));
}

/** Reads one hand-written session of `docs/tests/results/hardware/`. Latest result wins per line. */
export function parseHardware(file: string, source: string, known: ReadonlySet<string>): Run[] {
	const fail = (problem: string): never => {
		throw new Error(`${file}: ${problem}`);
	};
	let root: unknown;
	try {
		root = file.endsWith('.json') ? JSON.parse(source) : parseYaml(source, { schema: 'failsafe' });
	} catch (error) {
		return fail(error instanceof Error ? error.message : String(error));
	}
	if (!isObject(root)) return fail('the file is empty');
	const [date, tester, console, firmware] = ['date', 'tester', 'console', 'firmware'].map(
		(key) => text(root[key]).trim() || fail(`"${key}" is missing`)
	) as [string, string, string, string];
	if (!/^\d{4}-\d{2}-\d{2}$/.test(date) || Number.isNaN(Date.parse(date))) fail(`"${date}" is not a date such as 2026-12-31`);
	const results = root['results'];
	if (!Array.isArray(results) || results.length === 0) return fail('"results" must list at least one line');
	const seen = new Set<string>();
	return results.map((item: unknown): Run => {
		const entry = isObject(item) ? item : {};
		const id = text(entry['id']);
		const outcome = text(entry['result']);
		if (!known.has(id)) fail(`"${id}" is not a hardware line of the test book`);
		if (seen.has(id)) fail(`${id} appears twice`);
		seen.add(id);
		if (!OUTCOMES.includes(outcome)) fail(`the result of ${id} must be passed, failed or skipped`);
		const note = text(entry['note']).trim();
		if (outcome === 'failed' && !note) fail(`${id} failed: say what happened in "note"`);
		const run: Run = {
			kind: 'hardware',
			suite: console,
			name: id,
			outcome: outcome as Outcome,
			ms: null,
			proves: [id],
			session: { date, tester, console, firmware, file }
		};
		if (note) run.message = note;
		return run;
	});
}

/** Keeps the most recent session for each hardware line. */
export function latestHardware(runs: Run[]): Run[] {
	const latest = new Map<string, Run>();
	for (const run of runs) {
		const previous = latest.get(run.name);
		if (!previous || (run.session?.date ?? '') >= (previous.session?.date ?? '')) latest.set(run.name, run);
	}
	return [...latest.values()];
}
