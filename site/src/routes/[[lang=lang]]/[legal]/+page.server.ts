import { error } from '@sveltejs/kit';
import { SOURCE } from '#lib/config.ts';
import { IDENTITY_HELD_BY_HOST, PUBLISHER } from '#lib/legal/index.ts';
import { scrub } from '#lib/legal/scrub.ts';
import { CODES, DEFAULT } from '#lib/lang/languages.ts';
import { legalPath } from '#lib/lang/paths.ts';
import { alternates, messagesOf, offers } from '#lib/server/messages.ts';
import type { EntryGenerator, PageServerLoad } from './$types';

export const entries: EntryGenerator = async () => {
	const found = await Promise.all(
		CODES.map(async (code) => ((await offers(code, 'legal')) ? { lang: code === DEFAULT ? '' : code, legal: (await messagesOf(code)).legal?.slug ?? '' } : null))
	);
	return found.filter((entry) => entry !== null);
};

export const load: PageServerLoad = async ({ params }) => {
	const lang = params.lang ?? DEFAULT;
	const legal = (await messagesOf(lang)).legal;
	if (!legal || !(await offers(lang, 'legal')) || legal.slug !== params.legal) error(404, 'No such page');
	return { notice: scrub(legal.write(PUBLISHER, IDENTITY_HELD_BY_HOST, SOURCE), SOURCE), alternates: await alternates('legal', (code, messages) => legalPath(code, messages.legal?.slug ?? '')) };
};
