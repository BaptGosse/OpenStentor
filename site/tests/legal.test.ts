import { expect, test } from 'bun:test';
import { SOURCE, SOURCE_PUBLIC, type Source } from '../src/lib/config.ts';
import { pieces } from '../src/lib/guides/index.ts';
import { HOST, IDENTITY_HELD_BY_HOST, PUBLISHER, type Publisher } from '../src/lib/legal/publisher.ts';
import { messagesOf } from '../src/lib/server/messages.ts';
import { CODES } from './support.ts';
import type { Notice } from '../src/lib/legal/types.ts';
import { readFileSync } from 'node:fs';
import { WORKS } from '../src/lib/credits.ts';
import { credits, licences, COMPONENTS, KEPT, NOTO_COMMIT, TWEMOJI_TAG } from '../src/lib/server/licences.ts';

const LANGUAGES = ['en', 'fr'] as const;
const COUNTRY = { en: 'United States', fr: 'États-Unis' };
const MESSAGES = { en: await messagesOf('en'), fr: await messagesOf('fr') };
const notice = (lang: (typeof LANGUAGES)[number], form: Publisher = PUBLISHER, held: boolean = IDENTITY_HELD_BY_HOST, source: Source = SOURCE): Notice => {
	const write = MESSAGES[lang].legal?.write;
	if (!write) throw new Error(`No legal notice in ${lang}.`);
	return write(form, held, source);
};
const guide = (lang: (typeof LANGUAGES)[number], id: 'linux') => MESSAGES[lang].guides.library[id];
const NAMED: Publisher = { form: 'named', name: 'Ada Example' };
const COMPLETE: Publisher = { ...NAMED, address: '1 Example Street', telephone: '000', email: 'ada@example.org' };
const ANONYMOUS: Publisher = { form: 'anonymous' };
const FORMS: [Publisher, boolean][] = [NAMED, COMPLETE, ANONYMOUS].flatMap((form): [Publisher, boolean][] => [[form, true], [form, false]]);

const texts = (page: Notice): string[] => [
	page.title,
	page.seoTitle,
	page.description,
	page.lead,
	page.languages,
	...page.sections.flatMap((section) => [section.title, ...section.blocks.flatMap((block) => ('p' in block ? [block.p] : 'ul' in block ? block.ul : block.facts.flat()))])
];
const whole = (page: Notice) => texts(page).join('\n');

test('the host is named with its address in every form', () => {
	for (const lang of LANGUAGES) {
		for (const [form, held] of FORMS) {
			const text = whole(notice(lang, form, held));
			expect(text).toContain(HOST.name);
			expect(text).toContain(HOST.street);
			expect(text).toContain(COUNTRY[lang]);
		}
	}
});

test('a publisher shows what was decided, and nothing more', () => {
	for (const lang of LANGUAGES) {
		const named = whole(notice(lang, NAMED, false));
		expect(named).toContain('Ada Example');
		expect(named).not.toMatch(/undefined|Example Street|example\.org/);
		const complete = whole(notice(lang, COMPLETE, false));
		for (const value of ['1 Example Street', '000', 'ada@example.org']) expect(complete).toContain(value);
		expect(whole(notice(lang, ANONYMOUS, true))).not.toContain('Ada Example');
	}
});

test('the page says that the host holds the identity only when it does', () => {
	const claim = { en: /The host knows/, fr: /L’hébergeur connaît/ };
	for (const lang of LANGUAGES) {
		for (const form of [NAMED, ANONYMOUS]) {
			expect(whole(notice(lang, form, true))).toMatch(claim[lang]);
			expect(whole(notice(lang, form, false))).not.toMatch(claim[lang]);
		}
		expect(whole(notice(lang, COMPLETE, true))).not.toMatch(claim[lang]);
	}
});

test('the published notice shows no address, telephone number or e-mail of the publisher', () => {
	for (const lang of LANGUAGES) {
		const mails = whole(notice(lang)).match(/[\w.+-]+@[\w.-]+\w/g) ?? [];
		expect(mails.filter((mail) => !mail.endsWith('@github.com') && mail !== 'contact@baptgosse.eu')).toEqual([]);
		const terms = notice(lang).sections[0]?.blocks.flatMap((block) => ('facts' in block ? block.facts.map(([term]) => term) : []));
		expect(terms).toHaveLength(3);
	}
});

test('both languages have the same parts, the required ones first', () => {
	for (const [form, held] of FORMS) {
		const [en, fr] = LANGUAGES.map((lang) => notice(lang, form, held).sections.map((section) => section.id));
		expect(en).toEqual(fr ?? []);
		expect(new Set(en).size).toBe(en?.length ?? 0);
		expect(en?.slice(0, 3)).toEqual(['publisher', 'host', 'data']);
	}
});

test('every link leads somewhere, and the typography is the one of the site', () => {
	for (const lang of LANGUAGES) {
		for (const [form, held] of FORMS) {
			const page = notice(lang, form, held);
			const ids = page.sections.map((section) => section.id);
			for (const text of texts(page)) {
				expect(text).not.toMatch(/[—–]| {2}/);
				for (const piece of pieces(text)) {
					if (piece.kind !== 'link' || /^(https:\/\/|mailto:)/.test(piece.href)) continue;
					const [name = '', anchor = ''] = piece.href.split('#');
					if (name === '') expect(ids).toContain(anchor);
					else if (name === 'guide:linux') expect(guide(lang, 'linux').sections.map((section) => section.id)).toContain(anchor);
					else expect(['features', 'licences']).toContain(name);
				}
			}
		}
		const { seoTitle, description } = notice(lang);
		expect(`${seoTitle} | OpenStentor`.length).toBeLessThanOrEqual(72);
		expect(description.length).toBeGreaterThan(90);
		expect(description.length).toBeLessThanOrEqual(190);
	}
});

test('each library keeps its notice', () => {
	const text = licences();
	for (const { name } of [...COMPONENTS, ...KEPT]) expect(text).toContain(name);
	expect(text.match(/Copyright/g)?.length).toBeGreaterThanOrEqual(COMPONENTS.length + KEPT.length);
	expect(text).toContain('SIL OPEN FONT LICENSE');
});

test('the page of third-party works shows every work of the text file, with the same notice', () => {
	const text = licences();
	const works = credits();
	expect(works.map((work) => work.id).sort()).toEqual([...WORKS].sort());
	for (const work of works) {
		expect(text).toContain(work.text);
		expect(work.source).toMatch(/^https:\/\//);
		expect(work.author.length).toBeGreaterThan(2);
		expect(work.licence.length).toBeGreaterThan(2);
	}
	for (const { folder } of COMPONENTS) {
		const { version } = JSON.parse(readFileSync(`node_modules/${folder}/package.json`, 'utf8')) as { version: string };
		expect(works.map((work) => work.version)).toContain(`${folder} ${version}`);
	}
	expect(readFileSync('campaign/fonts.ts', 'utf8')).toContain(NOTO_COMMIT);
	expect(readFileSync('../assets/flags/CREDITS.md', 'utf8')).toContain(TWEMOJI_TAG);
});

test('the contact address is a link that works without a script, in every part that speaks of contact', () => {
	for (const lang of LANGUAGES) {
		const page = notice(lang, { form: 'named', name: 'Ada Example', email: 'contact@example.org' }, true);
		for (const id of ['publisher', 'reply', 'data', 'contact', 'accessibility']) {
			const section = page.sections.find((candidate) => candidate.id === id);
			const text = JSON.stringify(section);
			expect(text).toContain('[contact@example.org](mailto:contact@example.org)');
		}
		expect(JSON.stringify(page).includes('open an issue')).toBe(SOURCE_PUBLIC && lang === 'en');
		expect(JSON.stringify(notice(lang, { form: 'named', name: 'Ada Example' }, true))).not.toContain('mailto:');
	}
});

test('every language says the same four things about the maker, with a way to write', async () => {
	for (const code of CODES) {
		const write = (await messagesOf(code)).legal?.write;
		if (!write) continue;
		const section = write(NAMED, false, SOURCE).sections.find((one) => one.id === 'rode');
		expect(section?.blocks.length).toBe(5);
		const strong = section?.blocks.filter((block) => 'p' in block && block.p.startsWith('**')) ?? [];
		expect(strong.length).toBe(4);
		const display = 'p' in (section?.blocks[1] ?? {}) ? (section?.blocks[1] as { p: string }).p : '';
		expect(display).toContain('RØDE');
		const last = 'p' in (section?.blocks[4] ?? {}) ? (section?.blocks[4] as { p: string }).p : '';
		expect(last).toContain('#contact');
	}
});
