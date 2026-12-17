import { error } from '@sveltejs/kit';
import { CODES, DEFAULT } from '#lib/lang/languages.ts';
import { featuresPath } from '#lib/lang/paths.ts';
import { alternates, messagesOf, offers } from '#lib/server/messages.ts';
import { parity } from '#lib/server/parity.ts';
import { pictures } from '#lib/server/screenshots.ts';
import type { EntryGenerator, PageServerLoad } from './$types';

export const entries: EntryGenerator = async () => {
	const found = await Promise.all(CODES.map(async (code) => ((await offers(code, 'features')) ? { lang: code === DEFAULT ? '' : code } : null)));
	return found.filter((entry) => entry !== null);
};

export const load: PageServerLoad = async ({ params }) => {
	const lang = params.lang ?? DEFAULT;
	if (!(await offers(lang, 'features'))) error(404, 'No such page');
	const { features } = await messagesOf(lang);
	return { ...parity(lang, features), views: pictures(lang), features, alternates: await alternates('features', featuresPath) };
};
