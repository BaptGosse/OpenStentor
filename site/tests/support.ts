import { SOURCE } from '../src/lib/config.ts';
import { CODES, DEFAULT, type Code } from '../src/lib/lang/languages.ts';
import { PAGES, type Messages, type PageId, type Translation } from '../src/lib/lang/types.ts';
import { PUBLISHER } from '../src/lib/legal/publisher.ts';
import { offers, translationOf } from '../src/lib/server/messages.ts';

export { CODES, DEFAULT, PAGES };
export type { Code, Messages, PageId, Translation };

export const load = (code: Code): Promise<Translation> => translationOf(code);

/** The pages of a language that its folder says are translated. */
export async function done(code: Code): Promise<PageId[]> {
	const found: PageId[] = [];
	for (const page of PAGES) {
		const { fallback, messages } = await translationOf(code);
		if (!fallback.includes(page) && (page !== 'legal' || messages.legal)) found.push(page);
	}
	return found;
}

export const offered = async (code: Code, page: PageId): Promise<boolean> => offers(code, page);

/** The part of the messages a page is made of. */
export function part(messages: Messages, page: PageId): unknown {
	switch (page) {
		case 'home':
			return messages.home;
		case 'downloads':
			return messages.downloads;
		case 'guides':
			return messages.guides;
		case 'features':
			return messages.features;
		case 'tour':
			return messages.tour;
		case 'docs':
			return messages.docs;
		case 'tests':
			return messages.tests;
		case 'brand':
			return messages.brand;
		case 'legal':
			return messages.legal ? messages.legal.write(PUBLISHER, false, SOURCE) : null;
		case 'licence':
			return messages.licence;
		case 'credits':
			return messages.credits;
	}
}

export interface Leaf {
	path: string;
	text: string;
}

/**
 * Every text of a value, with its path.
 * The `code` of a block, the `slug`, the `id` and the day of a page are not texts.
 */
export function leaves(value: unknown, path = ''): Leaf[] {
	if (typeof value === 'string') return [{ path, text: value }];
	if (Array.isArray(value)) return value.flatMap((item, index) => leaves(item, `${path}[${index}]`));
	if (value && typeof value === 'object') {
		return Object.entries(value).flatMap(([key, item]) => (['slug', 'id', 'modified', 'code'].includes(key) ? [] : leaves(item, path ? `${path}.${key}` : key)));
	}
	return [];
}

/** The shape of a value: keys, and lengths of lists. */
const FORMS = ['zero', 'one', 'two', 'few', 'many', 'other'];

/** A text that depends on a count: its forms differ from a language to another. */
const isPlural = (value: object): boolean => 'other' in value && Object.keys(value).every((key) => FORMS.includes(key));

export const modelPath = (path: string): string => path.replace(/\.(zero|one|two|few|many)$/, '.other');

export function shape(value: unknown): unknown {
	if (value && typeof value === 'object' && !Array.isArray(value) && isPlural(value)) return 'plural';
	if (Array.isArray(value)) return value.map(shape);
	if (value && typeof value === 'object') return Object.fromEntries(Object.entries(value).map(([key, item]) => [key, shape(item)]));
	return typeof value;
}

export { CODES as ALL };
