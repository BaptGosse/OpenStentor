import { error, redirect } from '@sveltejs/kit';
import { SOURCE } from '#lib/config.ts';
import { DOCS, isDoc, RETIRED } from '#lib/docs.ts';
import { CODES, DEFAULT } from '#lib/lang/languages.ts';
import { docPath, docsPath } from '#lib/lang/paths.ts';
import { href } from '#lib/lang/resolve.ts';
import { pagesOf } from '#lib/server/docs.ts';
import { alternates, messagesOf, offers } from '#lib/server/messages.ts';
import type { EntryGenerator, PageServerLoad } from './$types';

export const entries: EntryGenerator = async () => {
	const found = await Promise.all(
		CODES.map(async (code) => ((await offers(code, 'docs')) ? [...DOCS, ...(code === DEFAULT ? Object.keys(RETIRED) : [])].map((slug) => ({ lang: code === DEFAULT ? '' : code, slug })) : []))
	);
	return found.flat();
};

export const load: PageServerLoad = async ({ params }) => {
	const lang = params.lang ?? DEFAULT;
	const retired = lang === DEFAULT ? RETIRED[params.slug] : undefined;
	if (retired) redirect(308, SOURCE.file(retired) ?? href(docsPath(DEFAULT)), { external: ['https://github.com'] });
	if (!isDoc(params.slug) || !(await offers(lang, 'docs'))) error(404, 'No such page');
	const { slug } = params;
	const page = (await pagesOf(lang)).find((candidate) => candidate.slug === slug);
	if (!page) error(404, 'No such page');
	const { title, html, headings, file } = page;
	const { docs } = await messagesOf(lang);
	return { slug, title, html, file, description: docs.pages[slug].description, contents: headings.filter((h) => h.depth === 2), alternates: await alternates('docs', (code) => docPath(code, slug)) };
};
