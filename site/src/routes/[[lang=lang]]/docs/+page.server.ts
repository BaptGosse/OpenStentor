import { error } from '@sveltejs/kit';
import { CODES, DEFAULT } from '#lib/lang/languages.ts';
import { docsPath } from '#lib/lang/paths.ts';
import { alternates, offers } from '#lib/server/messages.ts';
import type { EntryGenerator, PageServerLoad } from './$types';

export const entries: EntryGenerator = async () => {
	const found = await Promise.all(CODES.map(async (code) => ((await offers(code, 'docs')) ? { lang: code === DEFAULT ? '' : code } : null)));
	return found.filter((entry) => entry !== null);
};

export const load: PageServerLoad = async ({ params }) => {
	if (!(await offers(params.lang ?? DEFAULT, 'docs'))) error(404, 'No such page');
	return { alternates: await alternates('docs', docsPath) };
};
