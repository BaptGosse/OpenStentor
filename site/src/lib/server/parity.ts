import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { cells } from '#lib/campaign/book.ts';
import { ROOT } from '#lib/campaign/load.ts';
import type { Feature, FeatureGroup, FeatureState } from '#lib/parity.ts';
import { inline } from './markdown.ts';

/** Notes say what the console does. Sentences about other software stay in the repository. */
const ours = (notes: string) =>
	notes
		.split(/(?<=\.)\s+/)
		.filter((sentence) => !/official|RØDE|roadmap|\bplan\b|\bE\d+\b/i.test(sentence))
		.join(' ');

const FILE = 'docs/feature-parity.md';

function stateOf(value: string, notes: string): FeatureState | null {
	if (/^out of scope\b/.test(value)) return 'out-of-scope';
	if (/^partial\b/.test(value)) return 'partial';
	if (/^yes\b/.test(value)) return 'available';
	if (value === 'n/a') return 'console-only';
	if (value === 'no') return /\bout of scope\b/i.test(notes) ? 'out-of-scope' : 'planned';
	return null;
}

export function parity(): { groups: FeatureGroup[]; notReproduced: string } {
	const groups: FeatureGroup[] = [];
	let group: FeatureGroup | undefined;
	let closing = false;
	const last: string[] = [];
	readFileSync(join(ROOT, FILE), 'utf8')
		.split(/\r?\n/)
		.forEach((line, index) => {
			const title = /^##\s+(?:\d+\.\s+)?(.+)$/.exec(line)?.[1];
			if (title) {
				closing = /^not reproduced/i.test(title);
				group = { title, id: title.toLowerCase().replace(/[^a-z0-9]+/g, '-').replace(/^-|-$/g, ''), features: [] };
				if (!closing) groups.push(group);
				return;
			}
			if (closing) last.push(line);
			if (!group || closing || !line.startsWith('|')) return;
			const row = cells(line);
			if (row[0] === 'Feature' || row.every((c) => /^:?-+:?$/.test(c))) return;
			const [name = '', where = '', since = '', today = '', notes = ''] = row;
			const state = stateOf(today.toLowerCase(), notes);
			if (!state) throw new Error(`${FILE}:${index + 1}: unknown state "${today}" for "${name}"`);
			const detail = today.split(/:\s*(.*)/s)[1] ?? '';
			const feature: Feature = {
				name: inline(name),
				state,
				simulated: /\(sim\)/.test(today),
				where,
				since: since === '-' ? '' : since,
				notes: inline([detail && `${detail.charAt(0).toUpperCase()}${detail.slice(1)}.`, ours(notes)].filter(Boolean).join(' '))
			};
			group.features.push(feature);
		});
	return { groups: groups.filter((g) => g.features.length), notReproduced: inline(last.join(' ').trim()) };
}
