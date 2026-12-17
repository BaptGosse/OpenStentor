import { readFileSync } from 'node:fs';
import { join, resolve } from 'node:path';
import { cells } from '#lib/campaign/book.ts';
import { ROOT } from '#lib/campaign/load.ts';
import { DEFAULT, language, type Code } from '#lib/lang/languages.ts';
import { fill } from '#lib/lang/plural.ts';
import type { FeaturesCopy } from '#lib/lang/types.ts';
import type { Feature, FeatureGroup, FeatureState } from '#lib/parity.ts';
import { inline } from './markdown.ts';

/** Notes say what the console does. Sentences about other software stay in the repository. */
const OTHER = /official|RØDE|roadmap|\bplan\b|\bE\d+\b/i;
const SENTENCES = /(?<=[.。])\s+|(?<=。)/;

const FILE = 'docs/feature-parity.md';

interface Row {
	name: string;
	where: string;
	since: string;
	today: string;
	notes: string;
	line: number;
}

interface Section {
	title: string;
	rows: Row[];
	/** What is not in a table. */
	text: string;
}

/** Reads the file: its sections, each with its rows. The first line of a table is its head, the second its rule. */
export function sections(source: string): Section[] {
	const found: Section[] = [];
	let section: Section | undefined;
	let before = '';
	source.split(/\r?\n/).forEach((line, index) => {
		const title = /^##\s+(?:\d+\.\s+)?(.+)$/.exec(line)?.[1];
		if (title) {
			section = { title, rows: [], text: '' };
			found.push(section);
			before = '';
			return;
		}
		if (!section) return;
		if (!line.startsWith('|')) {
			before = '';
			section.text += `${line}\n`;
			return;
		}
		const previous = before;
		before = line;
		if (!previous || /^\|[\s:|-]+\|$/.test(line)) return;
		const [name = '', where = '', since = '', today = '', notes = ''] = cells(line);
		section.rows.push({ name, where, since, today, notes, line: index + 1 });
	});
	return found;
}

function stateOf(value: string, notes: string): FeatureState | null {
	if (value === 'out of scope') return 'out-of-scope';
	if (value === 'partial') return 'partial';
	if (value === 'yes' || value === 'yes (sim)') return 'available';
	if (value === 'n/a') return 'console-only';
	if (value === 'no') return /\bout of scope\b/i.test(notes) ? 'out-of-scope' : 'planned';
	return null;
}

const upper = (text: string) => text.replace(/^\p{L}/u, (letter) => letter.toUpperCase());

/** `console`, `console, app`, `none (help article)`, in the words of the language. */
export function whereSays(code: string, words: FeaturesCopy): string {
	const found = /^([a-z ,]+?)(?: \(help article\))?$/.exec(code.trim());
	const parts = (found?.[1] ?? '').split(/,\s*/).map((part) => (part === 'state tree' ? 'tree' : part));
	const known = (part: string): part is keyof FeaturesCopy['where'] => part in words.where;
	if (!found || !parts.every(known)) throw new Error(`${FILE}: "${code}" is not a known place`);
	const says = parts.map((part) => words.where[part as keyof FeaturesCopy['where']]).join(', ');
	return /\(help article\)/.test(code) ? `${says} (${words.where.article})` : says;
}

/** `1.0.0`, `1.6.3 (final 1.6.5)`, `app 2.0.110`, `Duo launch`, in the words of the language; `-` says nothing. */
export function sinceSays(code: string, words: FeaturesCopy): string {
	const value = code.trim();
	if (value === '-') return '';
	if (value === 'Duo launch') return words.since.duo;
	if (value === '1.0.0') return words.since.launch;
	const app = /^app ([\d.]+)$/.exec(value);
	if (app) return fill(words.since.app, { version: app[1] ?? '' });
	const found = /^([\d./, ]+?\d)(?: (beta|persistent))?(?: \((more control|final) ([\d.]+)\))?$/.exec(value);
	if (!found) throw new Error(`${FILE}: "${code}" is not a known firmware`);
	const [, versions = '', tag, remark, remarkVersion = ''] = found;
	const notes = [tag && words.since[tag as 'beta' | 'persistent'], remark && fill(words.since[remark === 'final' ? 'final' : 'moreControl'], { version: remarkVersion })].filter(Boolean);
	return `${fill(words.since.firmware, { version: versions })}${notes.length ? ` (${notes.join(', ')})` : ''}`;
}

/**
 * The table of the features in a language. What the program reads, the codes of the columns 2 to 4 and the sentences to keep, comes from the English file,
 * and the translated file must have the same sections, the same rows and the same codes; the words of the table are the language's.
 */
export function parity(code: Code, words: FeaturesCopy): { groups: FeatureGroup[]; notReproduced: string } {
	const model = sections(readFileSync(join(ROOT, FILE), 'utf8'));
	const own = code === DEFAULT ? model : sections(readFileSync(resolve('src/lib/lang', code, FILE), 'utf8'));
	if (own.length !== model.length) throw new Error(`${code}: the list of features has ${own.length} sections and the English one ${model.length}`);
	const rule = language(code).typo;
	const groups: FeatureGroup[] = [];
	let notReproduced = '';
	model.forEach((section, at) => {
		const mine = own[at] as Section;
		if (at === model.length - 1) {
			notReproduced = inline(mine.text.trim().replace(/\s*\n\s*/g, ' '), rule);
			return;
		}
		if (mine.rows.length !== section.rows.length) throw new Error(`${code}: section ${at + 1} of the list of features has ${mine.rows.length} rows and the English one ${section.rows.length}`);
		const features = section.rows.map((row, index): Feature => {
			const theirs = mine.rows[index] as Row;
			const here = `${code}/${FILE}:${theirs.line}`;
			if (row.where !== theirs.where || row.since !== theirs.since || row.today !== theirs.today) throw new Error(`${here}: the codes of the columns 2 to 4 are those of the English file`);
			const state = stateOf(row.today.toLowerCase(), row.notes);
			if (!state) throw new Error(`${FILE}:${row.line}: unknown state "${row.today}" for "${row.name}"`);
			const english = row.notes.split(SENTENCES).filter(Boolean);
			const translated = theirs.notes.split(SENTENCES).filter(Boolean);
			const kept = english.filter((sentence) => !OTHER.test(sentence)).length;
			if (kept !== english.length && kept !== 0 && translated.length !== english.length) throw new Error(`${here}: the notes have ${translated.length} sentences and the English ones ${english.length}`);
			const notes = kept === 0 ? [] : kept === english.length ? translated : translated.filter((_, i) => !OTHER.test(english[i] ?? ''));
			const origin = [whereSays(row.where, words), sinceSays(row.since, words)].filter(Boolean).join(', ');
			return {
				name: inline(theirs.name, rule),
				state,
				simulated: /\(sim\)/.test(row.today),
				origin: upper(origin),
				notes: inline(notes.join(' '), rule)
			};
		});
		groups.push({ title: mine.title, id: section.title.toLowerCase().replace(/[^a-z0-9]+/g, '-').replace(/^-|-$/g, ''), features });
	});
	return { groups: groups.filter((group) => group.features.length), notReproduced };
}
