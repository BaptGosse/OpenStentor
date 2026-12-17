import type { SearchEntry } from '../routes/[[lang=lang]]/search.json/+server.ts';

export interface Hit extends SearchEntry {
	excerpt: string;
}

function excerpt(text: string, word: string): string {
	const at = text.toLowerCase().indexOf(word);
	const start = Math.max(0, at - 50);
	const piece = text.slice(start, start + 150);
	return `${start > 0 ? '…' : ''}${piece}${start + 150 < text.length ? '…' : ''}`;
}

/** Sections containing every word, title matches first. */
export function search(entries: SearchEntry[], query: string, limit = 12): Hit[] {
	const words = query.toLowerCase().split(/\s+/).filter((w) => w.length > 1);
	const first = words[0];
	if (!first) return [];
	return entries
		.map((entry) => {
			const heading = entry.heading.toLowerCase();
			const page = entry.page.toLowerCase();
			const text = entry.text.toLowerCase();
			let score = 0;
			for (const word of words) {
				const points = (heading.includes(word) ? 6 : 0) + (page.includes(word) ? 2 : 0) + (text.includes(word) ? 1 : 0);
				if (points === 0) return { entry, score: 0 };
				score += points;
			}
			return { entry, score };
		})
		.filter((hit) => hit.score > 0)
		.sort((a, b) => b.score - a.score)
		.slice(0, limit)
		.map(({ entry }) => ({ ...entry, excerpt: excerpt(entry.text, first) }));
}
