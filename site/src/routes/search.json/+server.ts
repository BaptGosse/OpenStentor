import { json } from '@sveltejs/kit';
import { docs } from '#lib/server/docs.ts';

export const prerender = true;

export interface SearchEntry {
	page: string;
	slug: string;
	heading: string;
	id: string;
	text: string;
}

export function GET() {
	const entries: SearchEntry[] = docs().flatMap((page) =>
		page.sections.map((s) => ({ page: page.title, slug: page.slug, heading: s.heading, id: s.id, text: s.text }))
	);
	return json(entries);
}
