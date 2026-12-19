import { error } from '@sveltejs/kit';
import { CODES, DEFAULT } from '#lib/lang/languages.ts';
import { tourPath } from '#lib/lang/paths.ts';
import { alternates, messagesOf, offers } from '#lib/server/messages.ts';
import { tour } from '#lib/server/tour.ts';
import type { EntryGenerator, PageServerLoad } from './$types';

export const entries: EntryGenerator = async () => {
	const found = await Promise.all(CODES.map(async (code) => ((await offers(code, 'tour')) ? { lang: code === DEFAULT ? '' : code } : null)));
	return found.filter((entry) => entry !== null);
};

export const load: PageServerLoad = async ({ params }) => {
	const lang = params.lang ?? DEFAULT;
	if (!(await offers(lang, 'tour'))) error(404, 'No such page');
	return { tour: (await messagesOf(lang)).tour, shots: tour(), alternates: await alternates('tour', tourPath) };
};
