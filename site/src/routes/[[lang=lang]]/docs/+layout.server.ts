import { GUIDES } from '#lib/guides/index.ts';
import { DEFAULT } from '#lib/lang/languages.ts';
import { guidePath } from '#lib/lang/paths.ts';
import { pagesOf } from '#lib/server/docs.ts';
import { messagesOf } from '#lib/server/messages.ts';
import type { LayoutServerLoad } from './$types';

export const load: LayoutServerLoad = async ({ params }) => {
	const lang = params.lang ?? DEFAULT;
	const { docs, guides } = await messagesOf(lang);
	return {
		words: docs,
		pages: (await pagesOf(lang)).map(({ slug, title }) => ({ slug, title })),
		guideList: GUIDES.map((id) => ({ id, title: guides.library[id].title, summary: guides.library[id].summary, path: guidePath(lang, guides.library[id].slug) }))
	};
};
