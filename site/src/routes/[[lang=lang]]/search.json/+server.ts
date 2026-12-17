import { json } from '@sveltejs/kit';
import { CODES, DEFAULT } from '#lib/lang/languages.ts';
import { pagesOf } from '#lib/server/docs.ts';
import type { EntryGenerator, RequestHandler } from './$types';

export const prerender = true;

export interface SearchEntry {
	page: string;
	slug: string;
	heading: string;
	id: string;
	text: string;
}

export const entries: EntryGenerator = () => CODES.map((code) => ({ lang: code === DEFAULT ? '' : code }));

export const GET: RequestHandler = async ({ params }) => {
	const found: SearchEntry[] = (await pagesOf(params.lang ?? DEFAULT)).flatMap((page) =>
		page.sections.map((s) => ({ page: page.title, slug: page.slug, heading: s.heading, id: s.id, text: s.text }))
	);
	return json(found);
};
