import { error } from '@sveltejs/kit';
import { GUIDES, idOf } from '#lib/guides/index.ts';
import { CODES, DEFAULT } from '#lib/lang/languages.ts';
import { guidePath } from '#lib/lang/paths.ts';
import { alternates, messagesOf, offers } from '#lib/server/messages.ts';
import type { EntryGenerator, PageServerLoad } from './$types';

export const entries: EntryGenerator = async () => {
	const found = await Promise.all(
		CODES.map(async (code) => ((await offers(code, 'guides')) ? GUIDES.map((id) => ({ lang: code === DEFAULT ? '' : code, slug: '' + id })) : []))
	);
	const slugs = await Promise.all(
		found.flat().map(async ({ lang, slug }) => ({ lang, slug: (await messagesOf(lang || DEFAULT)).guides.library[slug as (typeof GUIDES)[number]].slug }))
	);
	return slugs;
};

export const load: PageServerLoad = async ({ params }) => {
	const lang = params.lang ?? DEFAULT;
	if (!(await offers(lang, 'guides'))) error(404, 'No such guide');
	const bundle = (await messagesOf(lang)).guides;
	const id = idOf(bundle.library, params.slug);
	if (!id) error(404, 'No such guide');
	return { id, guides: bundle, alternates: await alternates('guides', (code, messages) => guidePath(code, messages.guides.library[id].slug)) };
};
