import { expect, test } from 'bun:test';
import { guide, GUIDES, guidePath, idOf, indexPath, pieces, plain, words, type Guide } from '../src/lib/guides/index.ts';
import { address, jsonLd } from '../src/lib/seo.ts';

const LANGUAGES = ['en', 'fr'] as const;
const PAGES = new Set(['features', 'downloads', 'docs', 'tests']);

function texts(page: Guide): string[] {
	const blocks = page.sections.flatMap((section) => [section.title, ...section.blocks.flatMap((block) => ('p' in block ? [block.p] : 'ul' in block ? block.ul : 'ol' in block ? block.ol : 'code' in block ? [] : 'note' in block ? [block.note] : [...block.table.head, ...block.table.rows.flat()]))]);
	return [page.title, page.seoTitle, page.description, page.summary, page.lead, ...blocks, ...page.questions.flat()];
}

test('every guide exists in both languages with its own address', () => {
	for (const lang of LANGUAGES) {
		const slugs = GUIDES.map((id) => guide(lang, id).slug);
		expect(new Set(slugs).size).toBe(GUIDES.length);
		for (const id of GUIDES) expect(idOf(lang, guide(lang, id).slug)).toBe(id);
	}
	expect(guide('en', 'linux').title.replaceAll('\u00a0', ' ')).toBe('Use the RØDECaster Pro II on Linux');
	expect(guide('fr', 'linux').title.replaceAll('\u00a0', ' ')).toBe('Utiliser la RØDECaster Pro II sous Linux');
	expect(guidePath('fr', 'linux')).toBe('/fr/guides/rodecaster-pro-2-linux/');
	expect(indexPath('en')).toBe('/guides/');
});

test('titles and descriptions fit a page of results, agree with the heading, and start with what the reader wants to do', () => {
	for (const lang of LANGUAGES) {
		for (const id of GUIDES) {
			const page = guide(lang, id);
			expect(page.seoTitle).not.toMatch(/^R(Ø|O)DE/i);
			expect(page.title).not.toMatch(/^R(Ø|O)DE/i);
			expect(page.seoTitle).toBe(page.title);
			expect(`${page.seoTitle} | OpenStentor`.length).toBeLessThanOrEqual(60);
			expect(page.description.length).toBeGreaterThan(110);
			expect(page.description.length).toBeLessThanOrEqual(158);
		}
	}
});

test('each guide has sections with unique anchors and a visible list of questions', () => {
	for (const lang of LANGUAGES) {
		for (const id of GUIDES) {
			const page = guide(lang, id);
			const anchors = page.sections.map((section) => section.id);
			expect(new Set(anchors).size).toBe(anchors.length);
			expect(page.questions.length).toBeGreaterThanOrEqual(3);
			expect(page.modified).toMatch(/^\d{4}-\d{2}-\d{2}$/);
		}
	}
});

test('every link of a guide leads somewhere that exists', () => {
	for (const lang of LANGUAGES) {
		for (const id of GUIDES) {
			const page = guide(lang, id);
			for (const text of texts(page)) {
				for (const piece of pieces(text)) {
					if (piece.kind !== 'link') continue;
					const [name = '', anchor] = piece.href.split('#');
					if (/^https:\/\//.test(piece.href)) continue;
					if (piece.href.startsWith('#')) {
						expect([...page.sections.map((s) => s.id), 'questions']).toContain(anchor ?? '');
					} else if (name.startsWith('guide:')) {
						const target = name.slice(6);
						expect(GUIDES as readonly string[]).toContain(target);
						if (anchor) expect(guide(lang, target as (typeof GUIDES)[number]).sections.map((s) => s.id)).toContain(anchor);
					} else if (!name.startsWith('docs:')) expect(PAGES.has(name)).toBe(true);
				}
			}
		}
	}
});

test('the texts keep the typography of the site and the care for the maker’s trademarks', () => {
	for (const lang of LANGUAGES) {
		for (const id of GUIDES) {
			for (const text of texts(guide(lang, id))) {
				expect(text).not.toContain('—');
				expect(text).not.toContain('–');
				expect(text).not.toContain('  ');
			}
		}
		expect(words(lang).independence).toContain('RØDE');
		expect(words(lang).independence).toContain('OpenStentor');
	}
});

test('marks are split into text, code, strong and links', () => {
	expect(pieces('a `b` **c** [d](e)').map((piece) => piece.kind)).toEqual(['text', 'code', 'text', 'strong', 'text', 'link']);
	expect(plain('a `b` **c** [d](e)')).toBe('a b c d');
});

test('structured data cannot close its script element, and addresses are the public ones', () => {
	expect(jsonLd({ text: '</script><b>' })).not.toContain('<');
	expect(address('/fr/')).toBe('https://openstentor.baptgosse.eu/fr/');
	expect(address('/')).toBe('https://openstentor.baptgosse.eu/');
});
