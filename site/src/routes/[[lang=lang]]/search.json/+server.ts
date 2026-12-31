import { json } from '@sveltejs/kit';
import { CODES, DEFAULT, language } from '#lib/lang/languages.ts';
import { brandPath, licencePath } from '#lib/lang/paths.ts';
import { pagesOf } from '#lib/server/docs.ts';
import { messagesOf, offers } from '#lib/server/messages.ts';
import type { EntryGenerator, RequestHandler } from './$types';

export const prerender = true;

export interface SearchEntry {
	page: string;
	slug: string;
	heading: string;
	id: string;
	text: string;
	/** Where it is, when it is not a page of the help. */
	path?: string;
}

/** The page of the logo, part by part: someone who looks for the logo in the help finds it. */
async function brand(code: string): Promise<SearchEntry[]> {
	if (!(await offers(code, 'brand'))) return [];
	const { brand: text, chrome } = await messagesOf(code);
	const parts = [
		['story', text.heading.replace('\n', language(code).script === 'han' ? '' : ' '), text.lead, ...Object.values(text.steps).flatMap((step) => [step.title, step.text])],
		['colours', text.colours.title, text.colours.lead, text.colours.text, ...Object.values(text.colours.names)],
		['typeface', text.typeface.title, text.typeface.text],
		['files', text.files.title, text.files.text, ...Object.values(text.files.items).flatMap((item) => [item.name, item.use])],
		['rules', text.rules.title, text.rules.space.text, text.rules.size.text, text.rules.name.text],
		['rights', text.rights.title, text.rights.text, ...text.rights.may.items, ...text.rights.ask.items]
	] as const;
	return parts.map(([id, heading, ...texts]) => ({ page: chrome.brand, slug: 'brand', heading, id, text: texts.join(' '), path: brandPath(code) }));
}

/** The page of the licence, part by part: someone who asks the help whether they may reuse the code finds it. */
async function licence(code: string): Promise<SearchEntry[]> {
	if (!(await offers(code, 'licence'))) return [];
	const { licence: text, chrome } = await messagesOf(code);
	const parts = [
		['mpl', text.mpl.title, text.mpl.text, ...text.mpl.may.items, text.mpl.asks.text, ...text.mpl.asks.items, ...text.mpl.not.items],
		['reserved', text.reserved.title, text.reserved.text, ...text.reserved.items, text.reserved.tokens, text.reserved.consoles],
		['examples', text.examples.title, text.examples.text, ...Object.values(text.examples.cases).flatMap((item) => [item.case, item.answer])]
	] as const;
	return parts.map(([id, heading, ...texts]) => ({ page: chrome.licencePage, slug: 'licence', heading, id, text: texts.join(' '), path: licencePath(code) }));
}

export const entries: EntryGenerator = () => CODES.map((code) => ({ lang: code === DEFAULT ? '' : code }));

export const GET: RequestHandler = async ({ params }) => {
	const code = params.lang ?? DEFAULT;
	const found: SearchEntry[] = (await pagesOf(code)).flatMap((page) =>
		page.sections.map((s) => ({ page: page.title, slug: page.slug, heading: s.heading, id: s.id, text: s.text }))
	);
	return json([...found, ...(await brand(code)), ...(await licence(code))]);
};
