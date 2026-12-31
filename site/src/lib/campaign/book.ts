import { KINDS, type Check, type Epic, type Kind } from './types.ts';

export class BookError extends Error {
	override name = 'BookError';
	readonly problems: string[];

	constructor(problems: string[]) {
		super(`The test book has ${problems.length} problem(s):\n${problems.map((p) => `  ${p}`).join('\n')}`);
		this.problems = problems;
	}
}

const HEADER = ['id', 'kind', 'check', 'expected', 'result'];

/** Splits a table row, keeping pipes that are escaped or inside backticks. */
export function cells(row: string): string[] {
	const out: string[] = [];
	let cell = '';
	let code = false;
	const body = row.trim().replace(/^\|/, '');
	for (let i = 0; i < body.length; i++) {
		const c = body[i];
		if (c === '\\' && body[i + 1] === '|') {
			cell += '|';
			i++;
		} else if (c === '`') {
			code = !code;
			cell += c;
		} else if (c === '|' && !code) {
			out.push(cell.trim());
			cell = '';
		} else {
			cell += c;
		}
	}
	if (cell.trim()) out.push(cell.trim());
	return out;
}

/** Text of every code span of a cell. */
export function codeSpans(text: string): string[] {
	return [...text.matchAll(/`([^`]+)`/g)].map((m) => (m[1] ?? '').trim());
}

function isKind(value: string): value is Kind {
	return (KINDS as readonly string[]).includes(value);
}

/** Reads one `NN-name.md` file. Problems are added to `problems` as `file:line: text`. */
export function parseEpic(file: string, source: string, problems: string[]): Epic {
	const base = file.split('/').pop() ?? file;
	const number = /^(\d{2,})-[\w-]+\.md$/.exec(base)?.[1];
	const epic: Epic = { number: number ?? '', title: '', file, checks: [] };
	if (!number) {
		problems.push(`${file}:1: the file name must be NN-name.md, with the number of the epic`);
		return epic;
	}

	let inTable = false;
	let fenced = false;
	source.split(/\r?\n/).forEach((text, index) => {
		const at = `${file}:${index + 1}`;
		if (text.trimStart().startsWith('```')) fenced = !fenced;
		if (fenced) return;

		const heading = /^#\s+(.+)$/.exec(text);
		if (heading && !epic.title) {
			epic.title = (heading[1] ?? '').replace(/^Epic\s+\d+\s*[:.,]?\s*/i, '').replace(/`/g, '').trim();
		}

		if (!text.trimStart().startsWith('|')) {
			inTable = false;
			return;
		}
		const row = cells(text);
		if (!inTable) {
			const header = row.map((c) => c.toLowerCase());
			if (/^E\d+-\d+/.test(row[0] ?? '')) problems.push(`${at}: ${row[0]} is outside a table, remove the empty line above it`);
			if (header[0] !== 'id') return;
			if (HEADER.some((name, i) => header[i] !== name) || header.length !== HEADER.length) {
				problems.push(`${at}: the columns must be Id, Kind, Check, Expected, Result`);
				return;
			}
			inTable = true;
			return;
		}
		if (row.every((c) => /^:?-+:?$/.test(c))) return;
		if (row.length !== HEADER.length) {
			problems.push(`${at}: ${row.length} cells instead of 5 (write a literal pipe as \\|)`);
			return;
		}
		const [id = '', kind = '', check = '', expected = '', result = ''] = row;
		const kindName = kind.replace(/[*`]/g, '').toLowerCase();
		if (!/^E\d{2,}-\d{2,}[a-z]?$/.test(id)) {
			problems.push(`${at}: "${id}" is not an identifier such as E${number}-01`);
		} else if (!id.startsWith(`E${number}-`)) {
			problems.push(`${at}: ${id} is in the file of epic ${number}, it must start with E${number}-`);
		}
		if (!isKind(kindName)) {
			problems.push(`${at}: unknown kind "${kind}", expected ${KINDS.join(', ')}`);
			return;
		}
		if (!check) problems.push(`${at}: ${id} does not say what to check`);
		if (!expected) problems.push(`${at}: ${id} does not say what is expected`);
		if (result.toLowerCase() !== 'to run') {
			problems.push(`${at}: the result of ${id} must stay "to run": results come from reports, not from the book`);
		}
		epic.checks.push({ id, epic: number, kind: kindName, check, expected, file, line: index + 1 });
	});

	if (!epic.title) problems.push(`${file}:1: the file has no title`);
	if (epic.checks.length === 0) problems.push(`${file}:1: no table with the columns Id, Kind, Check, Expected, Result`);
	return epic;
}

export function parseBook(files: { file: string; source: string }[]): Epic[] {
	const problems: string[] = [];
	const epics = files
		.map(({ file, source }) => parseEpic(file, source, problems))
		.sort((a, b) => Number(a.number) - Number(b.number));
	const seen = new Map<string, string>();
	for (const check of epics.flatMap((e) => e.checks)) {
		const at = `${check.file}:${check.line}`;
		const first = seen.get(check.id);
		if (first) problems.push(`${at}: ${check.id} is already used at ${first}`);
		else seen.set(check.id, at);
	}
	if (problems.length) throw new BookError(problems);
	return epics;
}
