import type { Language } from '../seo.ts';
import { GUIDES_EN, WORDS_EN } from './en.ts';
import { GUIDES_FR, WORDS_FR } from './fr.ts';
import { GUIDES, type Guide, type GuideId, type Library, type Words } from './types.ts';

export { GUIDES, type Guide, type GuideId, type Words };

const LIBRARY: Record<Language, Library> = { en: GUIDES_EN, fr: GUIDES_FR };
const WORDS: Record<Language, Words> = { en: WORDS_EN, fr: WORDS_FR };

export const guide = (lang: Language, id: GuideId): Guide => LIBRARY[lang][id];
export const words = (lang: Language): Words => WORDS[lang];

/** Path of a guide on the site, without the base path of a preview. */
export const guidePath = (lang: Language, id: GuideId): string => `${lang === 'fr' ? '/fr' : ''}/guides/${guide(lang, id).slug}/`;
export const indexPath = (lang: Language): string => `${lang === 'fr' ? '/fr' : ''}/guides/`;
export const homePath = (lang: Language): string => (lang === 'fr' ? '/fr/' : '/');

export const idOf = (lang: Language, slug: string): GuideId | undefined => GUIDES.find((id) => guide(lang, id).slug === slug);

/** The text of a line without its marks, as search engines and screen readers should have it. */
export const plain = (text: string): string => text.replace(/\*\*([^*]+)\*\*/g, '$1').replace(/`([^`]+)`/g, '$1').replace(/\[([^\]]+)\]\([^)]+\)/g, '$1');

export type Piece = { text: string; kind: 'text' | 'code' | 'strong' } | { text: string; kind: 'link'; href: string };

/** Splits a line at its marks. */
export function pieces(text: string): Piece[] {
	const found: Piece[] = [];
	let last = 0;
	for (const match of text.matchAll(/\*\*([^*]+)\*\*|`([^`]+)`|\[([^\]]+)\]\(([^)]+)\)/g)) {
		if (match.index > last) found.push({ kind: 'text', text: text.slice(last, match.index) });
		if (match[1] !== undefined) found.push({ kind: 'strong', text: match[1] });
		else if (match[2] !== undefined) found.push({ kind: 'code', text: match[2] });
		else found.push({ kind: 'link', text: match[3] ?? '', href: match[4] ?? '' });
		last = match.index + match[0].length;
	}
	if (last < text.length) found.push({ kind: 'text', text: text.slice(last) });
	return found;
}
