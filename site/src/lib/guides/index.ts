import { GUIDES, type Block, type Guide, type GuideId, type Library, type Words } from './types.ts';

export { GUIDES, type Block, type Guide, type GuideId, type Library, type Words };

export const idOf = (library: Library, slug: string): GuideId | undefined => GUIDES.find((id) => library[id].slug === slug);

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
