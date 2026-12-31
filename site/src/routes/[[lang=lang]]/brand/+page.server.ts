import { existsSync, statSync } from 'node:fs';
import { error } from '@sveltejs/kit';
import { ARCHIVE, FOLDER, GUIDELINES } from '#lib/identity/kit.ts';
import { CODES, DEFAULT } from '#lib/lang/languages.ts';
import { brandPath } from '#lib/lang/paths.ts';
import { alternates, messagesOf, offers } from '#lib/server/messages.ts';
import type { EntryGenerator, PageServerLoad } from './$types';

export const entries: EntryGenerator = async () => {
	const found = await Promise.all(CODES.map(async (code) => ((await offers(code, 'brand')) ? { lang: code === DEFAULT ? '' : code } : null)));
	return found.filter((entry) => entry !== null);
};

/** The weight of a file that `campaign/brand.ts` makes before the build. */
function weight(name: string): number {
	const file = `static/${FOLDER}/${name}`;
	if (!existsSync(file)) throw new Error(`${file} is missing: run "bun run brand".`);
	return statSync(file).size;
}

export const load: PageServerLoad = async ({ params }) => {
	const lang = params.lang ?? DEFAULT;
	if (!(await offers(lang, 'brand'))) error(404, 'No such page');
	const { brand } = await messagesOf(lang);
	return { brand, weights: { archive: weight(ARCHIVE), fr: weight(GUIDELINES.fr), en: weight(GUIDELINES.en) }, alternates: await alternates('brand', brandPath) };
};
