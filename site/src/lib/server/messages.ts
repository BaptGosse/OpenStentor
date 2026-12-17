import { CODES, DEFAULT, type Code } from '#lib/lang/languages.ts';
import { NEEDS, PAGES, type Messages, type PageId, type Translation } from '#lib/lang/types.ts';

const cache = new Map<Code, Promise<Translation>>();

/** The texts of a language, read from its folder. */
export function translationOf(code: Code): Promise<Translation> {
	let found = cache.get(code);
	if (!found) {
		found = import(`../lang/${code}/index.ts`).then((module: { default: Translation }) => module.default);
		cache.set(code, found);
	}
	return found;
}

export const messagesOf = async (code: Code): Promise<Messages> => (await translationOf(code)).messages;

/** Whether a language offers a page: its texts are done, and so are those of the page it shows a part of. */
export async function offers(code: Code, page: PageId): Promise<boolean> {
	const { messages, fallback } = await translationOf(code);
	if (fallback.includes(page) || (page === 'legal' && !messages.legal)) return false;
	const needed = NEEDS[page];
	return needed ? offers(code, needed) : true;
}

export async function offeredPages(code: Code): Promise<Record<PageId, boolean>> {
	const found = await Promise.all(PAGES.map(async (page) => [page, await offers(code, page)] as const));
	return Object.fromEntries(found) as Record<PageId, boolean>;
}

/** The languages that have a home page: the ones the site shows in its menu. */
export async function liveCodes(): Promise<Code[]> {
	const live = await Promise.all(CODES.map(async (code) => ((await offers(code, 'home')) ? code : null)));
	return live.filter((code): code is Code => code !== null);
}

/** The address of a page in each language that offers it, for the menu, `hreflang` and the sitemap. */
export async function alternates(page: PageId, path: (code: Code, messages: Messages) => string): Promise<Record<Code, string>> {
	const found = await Promise.all(
		CODES.map(async (code) => ((await offers(code, page)) ? ([code, path(code, await messagesOf(code))] as const) : null))
	);
	return Object.fromEntries(found.filter((entry) => entry !== null));
}

/** The language a visitor of an address reads: its own when it is live, else the default. */
export async function readerOf(code: Code): Promise<Code> {
	return (await offers(code, 'home')) ? code : DEFAULT;
}
