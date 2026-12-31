import { existsSync } from 'node:fs';
import { codeOf, DEFAULT, language } from '#lib/lang/languages.ts';
import { GUIDES, type GuideId } from '#lib/guides/index.ts';
import { guidePath, homePath, legalPath } from '#lib/lang/paths.ts';
import { basePath } from '#lib/lang/resolve.ts';
import { liveCodes, messagesOf, offeredPages, readerOf } from '#lib/server/messages.ts';
import type { LayoutServerLoad } from './$types';

const picture = (code: string) => existsSync(`static/stills/social-${code}.jpg`);

/** The page for an address that does not exist is one file for every language: it holds each of them, and the head script shows the reader's. */
async function missingIn(live: string[]) {
	const found = await Promise.all(
		live.map(async (code) => {
			const [{ chrome }, offered] = await Promise.all([messagesOf(code), offeredPages(code)]);
			const { tag, name } = language(code);
			return [code, { tag, name, offered, legal: chrome.legal, home: homePath(code), logo: chrome.main, errors: chrome.errors }] as const;
		})
	);
	return Object.fromEntries(found);
}

export const load: LayoutServerLoad = async ({ url, route }) => {
	const base = basePath();
	const lang = await readerOf(codeOf(url.pathname.slice(base.length)));
	const [{ chrome, guides, legal }, offered, live] = await Promise.all([messagesOf(lang), offeredPages(lang), liveCodes()]);
	const reading = offered.guides ? lang : DEFAULT;
	const library = offered.guides ? guides.library : (await messagesOf(DEFAULT)).guides.library;
	const slugs = Object.fromEntries(GUIDES.map((id) => [id, library[id].slug])) as Record<GuideId, string>;
	const english = await messagesOf(DEFAULT);
	const own = [
		...(offered.guides ? GUIDES.map((id) => [guidePath(lang, slugs[id]), guidePath(DEFAULT, english.guides.library[id].slug)]) : []),
		...(offered.legal && legal && english.legal ? [[legalPath(lang, legal.slug), legalPath(DEFAULT, english.legal.slug)]] : [])
	];
	return {
		lang,
		chrome,
		offered,
		live,
		guideLinks: { lang: reading, slugs },
		linux: guidePath(reading, slugs.linux),
		legal: offered.legal && legal ? legalPath(lang, legal.slug) : null,
		social: picture(lang) ? lang : picture(DEFAULT) ? DEFAULT : null,
		fonts: existsSync(`static/fonts/${lang}.css`),
		neutral: lang === DEFAULT ? {} : (Object.fromEntries(own) as Record<string, string>),
		missing: route.id === '/404' ? await missingIn(live) : null
	};
};
