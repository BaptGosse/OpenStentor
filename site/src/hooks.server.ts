import { basePath } from '#lib/lang/resolve.ts';
import { codeOf, language } from '#lib/lang/languages.ts';
import { readerOf } from '#lib/server/messages.ts';
import type { Handle } from '@sveltejs/kit/hooks';

export const handle: Handle = async ({ event, resolve }) => {
	const base = basePath();
	const { tag, dir, script, hyphens } = language(await readerOf(codeOf(event.url.pathname.slice(base.length))));
	return resolve(event, {
		transformPageChunk: ({ html }) => html.replace('%lang%', tag).replace('%dir%', dir).replace('%script%', script).replace('%hyphens%', String(hyphens))
	});
};
