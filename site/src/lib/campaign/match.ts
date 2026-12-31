import { codeSpans } from './book.ts';
import type { Check, CheckResult, Epic, Run, Tally } from './types.ts';

/** Which unit tests a line asks for. */
interface TestQuery {
	package?: string;
	/** nextest binary id suffix: `null` for the library, `session` for tests/session.rs. */
	binary?: string | null;
	filters: string[];
	exact: boolean;
}

const VALUE_OPTIONS = new Set(['-p', '--package', '--test', '--bin', '--features', '-F', '--profile', '--target', '-j']);

/** Understands `cargo test` and `cargo nextest run` with the options used in the test book. */
export function parseCargoTest(command: string): TestQuery | null {
	const words = command.split(/\s+/);
	if (words[0] !== 'cargo') return null;
	let i: number;
	if (words[1] === 'test') i = 2;
	else if (words[1] === 'nextest' && words[2] === 'run') i = 3;
	else return null;

	const query: TestQuery = { filters: [], exact: false };
	for (; i < words.length; i++) {
		const word = words[i] ?? '';
		const [option = '', inline] = word.startsWith('--') ? word.split('=', 2) : [word];
		const value = () => inline ?? words[++i] ?? '';
		if (option === '-p' || option === '--package') query.package = value();
		else if (option === '--test') query.binary = value();
		else if (option === '--bin') query.binary = `bin/${value()}`;
		else if (option === '--lib') query.binary = null;
		else if (option === '--exact') query.exact = true;
		else if (VALUE_OPTIONS.has(option)) value();
		else if (!word.startsWith('-')) query.filters.push(word);
	}
	return query;
}

function globToRegExp(glob: string): RegExp {
	const source = glob.replace(/[.+?^${}()|[\]\\]/g, '\\$&').replace(/\*/g, '.*');
	return new RegExp(`(^|::)${source}$`);
}

/** A test name such as `session::reconnects` or `pads::*`. */
function isTestName(span: string): boolean {
	return /^[\w*-]+(::[\w*/-]+)+$/.test(span);
}

/** The name of a test alone, such as `a_frozen_console_is_declared_stalled`: three words at least. */
function isBareName(span: string): boolean {
	return /^[a-z][a-z0-9]*(_[a-z0-9]+){2,}$/.test(span);
}

/** The files of tests a line names: `tests/x.test.ts` of the site, `test/x.test.ts` of the Companion module. */
function testFiles(check: string): string[] {
	return codeSpans(check).flatMap((s) => s.match(/(?<![\w/])tests?\/[\w-]+\.test\.ts\b/g) ?? []);
}

function matchesQuery(run: Run, query: TestQuery): boolean {
	const cut = run.suite.indexOf('::');
	const pkg = cut < 0 ? run.suite : run.suite.slice(0, cut);
	const binary = cut < 0 ? null : run.suite.slice(cut + 2);
	if (query.package !== undefined && query.package !== pkg) return false;
	if (query.binary !== undefined && query.binary !== binary) return false;
	if (query.filters.length === 0) return true;
	return query.filters.some((f) => (query.exact ? run.name === f : run.name.includes(f)));
}

const normalise = (command: string) => command.replace(/\s+/g, ' ').trim();

/** The commands of a line, or nothing when the line also asks for something a command cannot prove. */
export function plainCommands(check: string): string[] {
	const rest = check.replace(/`[^`]+`/g, '').replace(/\b(and|then)\b/g, '').replace(/[\s,;.]/g, '');
	return rest === '' ? codeSpans(check).map(normalise) : [];
}

/** The groups of runs a line needs: each group must contain at least one run. */
function groups(check: Check, runs: Run[]): Run[][] {
	const own = runs.filter((r) => r.kind === check.kind);
	const claimed = own.filter((r) => r.proves?.includes(check.id));
	if (claimed.length) return [claimed];
	if (check.kind === 'unit') {
		const spans = codeSpans(check.check);
		const commands = spans.filter((s) => s === 'just test' || parseCargoTest(s));
		if (commands.length) {
			return commands.map((command) => {
				const query = parseCargoTest(command);
				return query ? own.filter((r) => matchesQuery(r, query)) : own;
			});
		}
		const files = testFiles(check.check);
		if (files.length) return files.map((file) => own.filter((r) => r.suite === file));
		return spans.filter((s) => isTestName(s) || isBareName(s)).map((name) => {
			const pattern = globToRegExp(name);
			return own.filter((r) => pattern.test(`${r.suite}::${r.name}`));
		});
	}
	if (check.kind === 'static') {
		return plainCommands(check.check).map((c) => own.filter((r) => r.command && normalise(r.command) === c));
	}
	return [];
}

/** Whether a report can ever be tied to this line without naming it. */
export function isLinkable(check: Check): boolean {
	if (check.kind === 'static') return plainCommands(check.check).length > 0;
	if (check.kind !== 'unit') return true;
	if (testFiles(check.check).length) return true;
	return codeSpans(check.check).some((s) => s === 'just test' || parseCargoTest(s) !== null || isTestName(s) || isBareName(s));
}

/**
 * A line passes when everything it names ran and passed. One failure fails it; a missing or
 * skipped run leaves it not run.
 */
export function evaluate(check: Check, runs: Run[]): CheckResult {
	const needed = groups(check, runs);
	const matched = [...new Set(needed.flat())];
	if (matched.some((r) => r.outcome === 'failed')) return { state: 'failed', runs: matched };
	if (matched.length === 0) return { state: 'not-run', runs: [] };
	if (needed.some((g) => g.length === 0)) {
		return { state: 'not-run', runs: matched, note: 'Some of the tests this line names did not run.' };
	}
	if (matched.some((r) => r.outcome === 'skipped')) {
		return { state: 'not-run', runs: matched, note: 'Some of the tests this line names were skipped.' };
	}
	return { state: 'passed', runs: matched };
}

export function tally(states: Iterable<CheckResult>): Tally {
	const count: Tally = { passed: 0, failed: 0, notRun: 0 };
	for (const { state } of states) count[state === 'not-run' ? 'notRun' : state]++;
	return count;
}

export function evaluateBook(epics: Epic[], runs: Run[]): Map<string, CheckResult> {
	return new Map(epics.flatMap((e) => e.checks).map((c) => [c.id, evaluate(c, runs)]));
}
