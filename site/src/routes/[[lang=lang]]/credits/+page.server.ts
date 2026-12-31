import { error } from '@sveltejs/kit';
import { CODES, DEFAULT } from '#lib/lang/languages.ts';
import { creditsPath } from '#lib/lang/paths.ts';
import { credits } from '#lib/server/licences.ts';
import { alternates, messagesOf, offers } from '#lib/server/messages.ts';
import type { EntryGenerator, PageServerLoad } from './$types';

export const entries: EntryGenerator = async () => {
	const found = await Promise.all(CODES.map(async (code) => ((await offers(code, 'credits')) ? { lang: code === DEFAULT ? '' : code } : null)));
	return found.filter((entry) => entry !== null);
};

export const load: PageServerLoad = async ({ params }) => {
	const lang = params.lang ?? DEFAULT;
	if (!(await offers(lang, 'credits'))) error(404, 'No such page');
	return { credits: (await messagesOf(lang)).credits, works: credits(), alternates: await alternates('credits', creditsPath) };
};
