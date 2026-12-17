import { error } from '@sveltejs/kit';
import { DEFAULT } from '#lib/lang/languages.ts';
import { homePath } from '#lib/lang/paths.ts';
import { home } from '#lib/server/home.ts';
import { alternates, liveCodes, messagesOf, offers } from '#lib/server/messages.ts';
import type { EntryGenerator, PageServerLoad } from './$types';

export const entries: EntryGenerator = async () => (await liveCodes()).map((code) => ({ lang: code === DEFAULT ? '' : code }));

export const load: PageServerLoad = async ({ params }) => {
	const lang = params.lang ?? DEFAULT;
	if (!(await offers(lang, 'home'))) error(404, 'No such page');
	const { copy, download } = (await messagesOf(lang)).home;
	return { ...(await home(lang)), copy, download, alternates: await alternates('home', homePath) };
};
