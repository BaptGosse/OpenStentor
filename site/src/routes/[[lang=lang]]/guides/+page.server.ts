import { error } from '@sveltejs/kit';
import { DEFAULT } from '#lib/lang/languages.ts';
import { guidesPath } from '#lib/lang/paths.ts';
import { alternates, messagesOf, offers } from '#lib/server/messages.ts';
import { CODES } from '#lib/lang/languages.ts';
import type { EntryGenerator, PageServerLoad } from './$types';

export const entries: EntryGenerator = async () => {
	const found = await Promise.all(CODES.map(async (code) => ((await offers(code, 'guides')) ? { lang: code === DEFAULT ? '' : code } : null)));
	return found.filter((entry) => entry !== null);
};

export const load: PageServerLoad = async ({ params }) => {
	const lang = params.lang ?? DEFAULT;
	if (!(await offers(lang, 'guides'))) error(404, 'No such page');
	return { guides: (await messagesOf(lang)).guides, alternates: await alternates('guides', guidesPath) };
};
