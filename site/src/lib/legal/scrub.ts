import { LICENCE_URL, REPOSITORY, type Source } from '../config.ts';
import type { Block, Notice } from './types.ts';

const LINK = new RegExp(`\\[([^\\]]+)\\]\\((https://github\\.com/${REPOSITORY}[^)]*)\\)`, 'g');

/**
 * While the repository is private, a notice written with links into it shows their words instead, and the licence
 * points to its public text. The notices of the languages that were written before the switch need nothing more.
 */
export function scrub(notice: Notice, source: Source): Notice {
	if (source.open) return notice;
	const clean = (text: string) => text.replace(LINK, (_, words: string, target: string) => (target.endsWith('/blob/main/LICENSE') ? `[${words}](${LICENCE_URL})` : words));
	const block = (item: Block): Block => {
		if ('p' in item) return { p: clean(item.p) };
		if ('ul' in item) return { ul: item.ul.map(clean) };
		return { facts: item.facts.map(([term, text]): [string, string] => [term, clean(text)]) };
	};
	return { ...notice, lead: clean(notice.lead), sections: notice.sections.map((section) => ({ ...section, blocks: section.blocks.map(block) })) };
}
