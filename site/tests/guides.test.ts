import { expect, test } from 'bun:test';
import { GUIDES, idOf, pieces, plain, type Guide } from '../src/lib/guides/index.ts';
import { guidePath, guidesPath } from '../src/lib/lang/paths.ts';
import { address, jsonLd } from '../src/lib/seo.ts';
import { alternates, messagesOf, offers } from '../src/lib/server/messages.ts';
import { CODES } from './support.ts';

const PAGES = new Set(['home', 'features', 'downloads', 'docs', 'tests']);

async function withGuides() {
	const found = [];
	for (const code of CODES) if (await offers(code, 'guides')) found.push({ code, bundle: (await messagesOf(code)).guides });
	return found;
}

function texts(page: Guide): string[] {
	const blocks = page.sections.flatMap((section) => [section.title, ...section.blocks.flatMap((block) => ('p' in block ? [block.p] : 'ul' in block ? block.ul : 'ol' in block ? block.ol : 'code' in block ? [] : 'note' in block ? [block.note] : [...block.table.head, ...block.table.rows.flat()]))]);
	return [page.title, page.seoTitle, page.description, page.summary, page.lead, ...blocks, ...page.questions.flat()];
}

test('every guide of a language has its own address, and the address finds the guide again', async () => {
	for (const { code, bundle } of await withGuides()) {
		const slugs = GUIDES.map((id) => bundle.library[id].slug);
		expect(new Set(slugs).size).toBe(GUIDES.length);
		for (const id of GUIDES) expect(idOf(bundle.library, bundle.library[id].slug)).toBe(id);
		expect(slugs.every((slug) => /^[a-z0-9-]+$/.test(slug))).toBe(true);
		expect(guidesPath(code)).toBe(code === 'en' ? '/guides/' : `/${code}/guides/`);
	}
	expect(guidePath('fr', 'rodecaster-pro-2-linux')).toBe('/fr/guides/rodecaster-pro-2-linux/');
});

test('titles and descriptions of the guides fit a page of results, agree with the heading and start with what the reader wants to do', async () => {
	for (const { code, bundle } of await withGuides()) {
		if (code !== 'en' && code !== 'fr') continue;
		for (const id of GUIDES) {
			const page = bundle.library[id];
			expect(page.seoTitle).toBe(page.title);
			expect(page.title).not.toMatch(/^R(Ø|O)DE/i);
			expect(`${page.seoTitle} | OpenStentor`.length).toBeLessThanOrEqual(60);
			expect(page.description.length).toBeGreaterThan(110);
			expect(page.description.length).toBeLessThanOrEqual(158);
		}
	}
	const linux = (await withGuides()).find(({ code }) => code === 'en')?.bundle.library.linux.title.replaceAll('\u00a0', ' ');
	expect(linux).toBe('Use the RØDECaster Pro II on Linux');
});

test('each guide has sections with unique anchors and a visible list of questions', async () => {
	for (const { bundle } of await withGuides()) {
		for (const id of GUIDES) {
			const page = bundle.library[id];
			const anchors = page.sections.map((section) => section.id);
			expect(new Set(anchors).size).toBe(anchors.length);
			expect(page.questions.length).toBeGreaterThanOrEqual(3);
			expect(page.modified).toMatch(/^\d{4}-\d{2}-\d{2}$/);
		}
	}
});

test('every link of a guide leads somewhere that exists', async () => {
	for (const { bundle } of await withGuides()) {
		for (const id of GUIDES) {
			const page = bundle.library[id];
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
						if (anchor) expect(bundle.library[target as (typeof GUIDES)[number]].sections.map((s) => s.id)).toContain(anchor);
					} else if (!name.startsWith('docs:')) expect(PAGES.has(name)).toBe(true);
				}
			}
		}
	}
});

test('the guides of every language are the same guides: same sections and the same questions', async () => {
	const all = await withGuides();
	const english = all.find(({ code }) => code === 'en')?.bundle;
	expect(english).toBeDefined();
	for (const { bundle } of all) {
		for (const id of GUIDES) {
			expect(bundle.library[id].sections.length).toBe(english?.library[id].sections.length ?? 0);
			expect(bundle.library[id].questions.length).toBe(english?.library[id].questions.length ?? 0);
		}
	}
});

test('the address of a guide in each language is listed for the menu, hreflang and the sitemap', async () => {
	const found = await alternates('guides', (code, messages) => guidePath(code, messages.guides.library.linux.slug));
	expect(found['en']).toBe('/guides/rodecaster-pro-2-linux/');
	expect(found['fr']).toBe('/fr/guides/rodecaster-pro-2-linux/');
	for (const { code } of await withGuides()) expect(found[code]).toBeDefined();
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
