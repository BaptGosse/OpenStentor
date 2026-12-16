import { error } from '@sveltejs/kit';
import { docs } from '#lib/server/docs.ts';
import type { EntryGenerator, PageServerLoad } from './$types';

export const entries: EntryGenerator = () => docs().map(({ slug }) => ({ slug }));

export const load: PageServerLoad = ({ params }) => {
	const page = docs().find((d) => d.slug === params.slug.replace(/\/$/, ''));
	if (!page) error(404, 'No such page');
	const { title, html, headings, file, sections } = page;
	return { title, html, file, description: sections[0]?.text.slice(0, 160) ?? title, contents: headings.filter((h) => h.depth === 2) };
};
