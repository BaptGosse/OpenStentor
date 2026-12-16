import { error } from '@sveltejs/kit';
import { GUIDES, guide, idOf } from '#lib/guides/index.ts';
import type { EntryGenerator, PageServerLoad } from './$types';

export const entries: EntryGenerator = () => GUIDES.map((id) => ({ slug: guide('en', id).slug }));

export const load: PageServerLoad = ({ params }) => {
	const id = idOf('en', params.slug);
	if (!id) error(404, 'No such guide');
	return { id };
};
