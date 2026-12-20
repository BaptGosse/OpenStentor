import { describe, expect, test } from 'bun:test';
import { existsSync } from 'node:fs';
import { join } from 'node:path';
import { COMPATIBLE, NAME } from '../src/lib/brand.ts';
import { typo } from '../src/lib/i18n.ts';
import { DEFAULT, LANGUAGES, language } from '../src/lib/lang/languages.ts';
import { pseudo } from '../src/lib/lang/pseudo.ts';
import { HOST, PUBLISHER } from '../src/lib/legal/publisher.ts';
import { pieces } from '../src/lib/guides/index.ts';
import { ALL, done, leaves, load, modelPath, part, shape, type Messages, type PageId } from './support.ts';

/** Words that are the same in every language of sound people, or that no one translates. */
const KEPT = [HOST.name, HOST.street, PUBLISHER.form === 'named' ? PUBLISHER.name : '', NAME, COMPATIBLE, 'RØDECaster', 'RØDE', 'Linux', 'Windows', 'macOS', 'BSD', 'FreeBSD', 'OpenBSD', 'NetBSD', 'DragonFly', 'Fedora', 'Debian', 'Ubuntu', 'Arch', 'Intel', 'AMD', 'ARM', 'RISC-V', 'PipeWire', 'GitHub', 'USB', 'SHA-256', 'PKGBUILD', 'Rust', 'Pro', 'II', 'Duo', 'EQ', 'RHEL', 'AlmaLinux', 'Rocky', 'openSUSE', 'Alpine', 'postmarketOS', 'NixOS', 'Nix', 'Void', 'Slackware', 'OBS', 'Icecast', 'SHOUTcast', 'AzuraCast', 'VLC', 'VBAN', 'RTSP', 'NDI®'];
/** Loanwords that stay the same where the sound people of a country use them. A translator may add one here, with a reason in the commit. */
const LOANWORDS = new Set(['web', 'tests', 'test', 'guides', 'guide', 'shows', 'show', 'fader', 'faders', 'pad', 'pads', 'mix', 'mixes', 'chat', 'gain', 'firmware', 'mute', 'download', 'distribution', 'contact', 'console', 'source', 'version', 'no', 'ok', 'vu', 'file', 'beta', 'commit', 'crate', 'hardware', 'total']);

/** Words that one language writes like English, because its speakers do. Each translator keeps their own line. */
const OWN: Partial<Record<string, readonly string[]>> = {
	de: ['host', 'system', 'simulator', 'game', 'hosting', 'in', 'unit'],
	nl: ['violet', 'help', 'processor', 'game', 'host', 'simulator', 'checksum', 'bit', 'multitrack in', 'in', 'unit', 'effect', 'low cut', 'camera'],
	da: ['violet', 'processor', 'system', 'simulator', 'host'],
	it: ['home', 'in', 'area', 'end to end', 'camera'],
	fr: ['notes', 'date', 'violet', 'graphite', 'licence', 'documentation', 'compositions'],
	es: ['coral'],
	ru: [],
	zh: []
};
const isLoan = (code: string, text: string) => {
	const word = strip(text).toLowerCase().replace(/[^\p{L} ]/gu, '').trim();
	return LOANWORDS.has(word) || (OWN[code]?.includes(word) ?? false);
};

/** Names printed on the console, which no language changes. */
const PRINTED = new Set(['System, Chat, Game, Music, Virtual A, Virtual B', 'Noise gate', 'De-esser', 'Limiter', 'Compressor', 'Equalizer']);

const strip = (text: string) => KEPT.filter(Boolean).reduce((rest, word) => rest.replace(new RegExp(`(?<!\\p{L})${word.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')}(?!\\p{L})`, 'gu'), ''), text.replaceAll(' ', ' ').replace(/\{\w+\}/g, ''));
const hasWords = (text: string) => /\p{L}/u.test(strip(text.replace(/`[^`]*`/g, '').replace(/\[[^\]\s]*\.[^\]\s]*\]\(https?:[^)]*\)/g, '')));
const english = await load(DEFAULT);
const LIMITS = { latin: { title: 72, short: 60, description: [90, 190] }, cyrillic: { title: 72, short: 60, description: [90, 190] }, han: { title: 36, short: 30, description: [45, 110] } } as const;
const FORBIDDEN_DASHES = /[—–]/;

test('the list of languages has each language once, with a flag that exists and a folder', () => {
	const codes = LANGUAGES.map((entry) => entry.code);
	expect(new Set(codes).size).toBe(codes.length);
	expect(new Set(LANGUAGES.map((entry) => entry.tag)).size).toBe(codes.length);
	expect(new Set(LANGUAGES.map((entry) => entry.locale)).size).toBeGreaterThanOrEqual(codes.length - 1);
	expect(codes[0]).toBe(DEFAULT);
	for (const entry of LANGUAGES) {
		expect(entry.dir === 'ltr' || entry.dir === 'rtl').toBe(true);
		expect(entry.name.length).toBeGreaterThan(1);
		expect(entry.code).toMatch(/^[a-z]{2,3}$/);
		expect(entry.locale).toMatch(/^[a-z]{2,3}_[A-Z]{2}$/);
		expect(() => new Intl.NumberFormat(entry.formats)).not.toThrow();
		expect(existsSync(join(import.meta.dir, `../src/lib/lang/${entry.code}/index.ts`))).toBe(true);
		if (entry.flag) expect(existsSync(join(import.meta.dir, `../../assets/flags/${entry.flag}.svg`))).toBe(true);
	}
	expect(LANGUAGES.map((entry) => entry.code)).toEqual(['en', 'fr', 'de', 'nl', 'it', 'es', 'zh', 'ru', 'da']);
});

describe.each(ALL.map((code) => [code]))('language %s', (code) => {
	const entry = language(code);

	test('says which of its pages are not done, and only pages that exist', async () => {
		const { fallback } = await load(code);
		for (const page of fallback) expect(['home', 'downloads', 'guides', 'features', 'tour', 'docs', 'tests', 'brand', 'legal', 'licence', 'credits']).toContain(page);
		expect(new Set(fallback).size).toBe(fallback.length);
		if (code === DEFAULT) expect(fallback).toEqual([]);
		const { messages } = await load(code);
		if (english.messages.legal && !fallback.includes('legal')) expect(messages.legal).not.toBeNull();
	});

	test('has every text of English: the same keys, the same lists', async () => {
		const { messages } = await load(code);
		expect(shape({ ...messages, legal: null })).toEqual(shape({ ...english.messages, legal: null }));
		for (const scene of Object.keys(english.messages.home.copy.scenes)) expect(Object.keys(messages.home.copy.scenes)).toContain(scene);
		expect(messages.home.copy.channels.length).toBe(english.messages.home.copy.channels.length);
		expect(messages.home.download.steps.length).toBe(english.messages.home.download.steps.length);
		expect(messages.home.download.compatible.rows.length).toBe(english.messages.home.download.compatible.rows.length);
	});

	test('shows the independence of the project, with the names unchanged', async () => {
		const { messages } = await load(code);
		for (const text of [messages.chrome.legal, messages.guides.words.independence]) {
			expect(text).toContain('RØDE');
			expect(text).toContain(NAME);
		}
		expect(messages.home.copy.note).toContain('RØDE');
		expect(messages.home.copy.pictured.replace(COMPATIBLE, '')).toContain('RØDE');
		expect(messages.home.copy.pictured).toContain(COMPATIBLE);
		expect(messages.chrome.legal).toContain('RØDECaster Pro II');
		expect(messages.chrome.social).toContain(NAME);
		expect(messages.chrome.social).toContain('RØDE');
		expect(messages.chrome.byline).toContain('RØDECaster Pro II');
		expect(messages.chrome.byline).toContain('RØDE');
	});

	test('keeps the typography of its language and the owner’s: no long dash, no double space, no straight quotes', async () => {
		const { messages } = await load(code);
		for (const page of await done(code)) {
			for (const { path, text } of leaves(part(messages, page))) {
				const here = `${code} ${page} ${path}`;
				if (!['ru', 'zh'].includes(code)) expect(FORBIDDEN_DASHES.test(text), here).toBe(false);
				expect(text.includes('  '), here).toBe(false);
				expect(text, here).toBe(text.trim());
				const prose = text.replace(/`[^`]*`/g, '').replace(/\]\([^)]*\)/g, ']');
				expect(/"/.test(prose), `${here} has a straight quote`).toBe(false);
				expect(/\p{L}'\p{L}/u.test(prose), `${here} has a straight apostrophe`).toBe(false);
				expect(typo(typo(text, code), code), here).toBe(typo(text, code));
			}
		}
		for (const { path, text } of leaves(messages.chrome)) expect(text.includes('  '), `${code} chrome ${path}`).toBe(false);
	});

	test('translates what it has done: no English left but the names and the loanwords', async () => {
		if (code === DEFAULT) return;
		const { messages } = await load(code);
		const untranslated: string[] = [];
		for (const page of await done(code)) {
			const mine = leaves(part(messages, page));
			const theirs = new Map(leaves(part(english.messages, page)).map(({ path, text }) => [path, text]));
			for (const { path, text } of mine) {
				const same = theirs.get(modelPath(path)) === text;
				const loan = isLoan(code, text);
				if (same && hasWords(text) && !loan && !PRINTED.has(text)) untranslated.push(`${code} ${page} ${path} is still English: ${text.slice(0, 60)}`);
			}
		}
		if (untranslated.length) throw new Error(untranslated.join('\n'));
		for (const { path, text } of leaves(messages.chrome)) {
			if (path === 'errors.missing.seo') continue;
			const same = new Map(leaves(english.messages.chrome).map((leaf) => [leaf.path, leaf.text])).get(path) === text;
			const loan = isLoan(code, text);
			if (same && hasWords(text) && !loan && (await done(code)).length > 0) throw new Error(`${code} chrome ${path} is still English: ${text.slice(0, 60)}`);
		}
	});

	test('keeps the links, the code and the marks of English in each text, and the values its functions are given', async () => {
		const { messages } = await load(code);
		for (const page of await done(code)) {
			const theirs = new Map(leaves(part(english.messages, page)).map(({ path, text }) => [path, text]));
			for (const { path, text } of leaves(part(messages, page))) {
				const model = theirs.get(modelPath(path));
				if (model === undefined) continue;
				const marks = (value: string) => pieces(value).filter((piece) => piece.kind !== 'text');
				const links = (value: string) => marks(value).filter((piece) => piece.kind === 'link').map((piece) => ('href' in piece ? (piece.href.startsWith('https://') ? 'https' : piece.href.split('#')[0] || '#') : ''));
				const codes = (value: string) => marks(value).filter((piece) => piece.kind === 'code').map((piece) => piece.text);
				const here = `${code} ${page} ${path}`;
				expect(links(text), here).toEqual(links(model));
				expect(codes(text), here).toEqual(codes(model));
				expect(marks(text).filter((piece) => piece.kind === 'strong').length, here).toBe(marks(model).filter((piece) => piece.kind === 'strong').length);
				expect(text.split('\n').length, `${here} lines`).toBe(model.split('\n').length);
				const holes = (value: string) => [...new Set(value.match(/\{\w+\}/g) ?? [])].sort();
				if (/\.(zero|one|two|few|many)$/.test(path)) for (const hole of holes(text)) expect(holes(model), here).toContain(hole);
				else expect(holes(text), `${here} placeholders`).toEqual(holes(model));
			}
		}
	});

	test('has titles and descriptions that fit a page of results', async () => {
		const { messages } = await load(code);
		const limit = LIMITS[entry.script];
		const pages = await done(code);
		const check = (title: string, description: string, what: string, longest: number = limit.description[1]) => {
			expect((title.includes(NAME) ? title : `${title} | ${NAME}`).length, `${what} title`).toBeLessThanOrEqual(limit.title);
			expect(title.length, `${what} title`).toBeGreaterThan(8);
			expect(description.length, `${what} description`).toBeGreaterThanOrEqual(limit.description[0]);
			expect(description.length, `${what} description`).toBeLessThanOrEqual(longest);
		};
		if (pages.includes('home')) check(messages.home.copy.title, messages.home.copy.description, 'home', entry.script === 'han' ? 140 : 230);
		if (pages.includes('downloads')) check(messages.downloads.title, messages.downloads.description, 'downloads');
		if (pages.includes('features')) check(messages.features.title, messages.features.description, 'features');
		if (pages.includes('tour')) check(messages.tour.title, messages.tour.description, 'tour', Math.min(158, limit.description[1]));
		if (pages.includes('docs')) {
			check(messages.docs.title, messages.docs.description, 'docs');
			for (const [id, { description }] of Object.entries(messages.docs.pages)) check(messages.docs.title, description, `docs ${id}`);
		}
		if (pages.includes('tests')) check(messages.tests.title, messages.tests.description, 'tests');
		if (pages.includes('brand')) check(messages.brand.title, messages.brand.description, 'brand', Math.min(158, limit.description[1]));
		if (pages.includes('licence')) check(messages.licence.title, messages.licence.description, 'licence', Math.min(158, limit.description[1]));
		if (pages.includes('credits')) check(messages.credits.title, messages.credits.description, 'credits', Math.min(158, limit.description[1]));
		if (pages.includes('guides'))
			for (const guide of Object.values(messages.guides.library)) {
				check(guide.seoTitle, guide.description, guide.slug);
				expect(guide.seoTitle).not.toMatch(/^R(Ø|O)DE/i);
				expect(guide.title).not.toMatch(/^R(Ø|O)DE/i);
			}
	});

	test('writes its texts for its own script', async () => {
		const { messages } = await load(code);
		const pages = await done(code);
		if (!pages.includes('home')) return;
		const titles = Object.values(messages.home.copy.scenes).map((scene) => scene.title).join('');
		if (entry.script === 'cyrillic') expect(titles).toMatch(/\p{Script=Cyrillic}/u);
		if (entry.script === 'han') expect(titles).toMatch(/\p{Script=Han}/u);
		if (entry.script === 'latin' && code !== DEFAULT) expect(titles).not.toMatch(/\p{Script=Han}|\p{Script=Cyrillic}/u);
		for (const name of messages.home.copy.channels) expect(name.length).toBeGreaterThan(0);
		expect(messages.home.copy.channels.length).toBe(6);
	});
});

test('the pseudo-language is longer by a third, with accents, and keeps names, links and code', () => {
	const text = 'Pick your **microphone** and run `cargo run` in the [guide](guide:linux) with OpenStentor.';
	const made = pseudo(text);
	expect(pseudo('Pick your microphone and start talking').length).toBeGreaterThan('Pick your microphone and start talking'.length * 1.3);
	expect(made).toContain('`cargo run`');
	expect(made).toContain('](guide:linux)');
	expect(made).toContain('OpenStentor');
	expect(made).toMatch(/[áéíóúüñç]/);
	expect(pseudo({ slug: 'keep-me', title: 'Hello' })).toEqual({ slug: 'keep-me', title: pseudo('Hello') });
	expect(pseudo('Fader {number}, {name}')).toContain('{number}, {name}');
});

test('English holds the texts moved from the first version of the site', async () => {
	const { messages } = english;
	expect(messages.home.copy.scenes.opening.title).toBe('Sounds like\na plan.');
	expect(messages.home.copy.scenes.faders.title).toBe('Move the faders from either side');
	expect(messages.chrome.docs).toBe('Help');
	const fr = (await load('fr')).messages;
	expect(fr.home.copy.scenes.opening.title).toBe('Ça va\ns’entendre.');
	expect(fr.chrome.licence[1]).toBe('licence publique Mozilla 2.0');
	expect(fr.home.download.button.file).toBe('Télécharger pour {name}');
});

test('a page is offered in a language when it is written there, and only then', async () => {
	const { offers } = await import('../src/lib/server/messages.ts');
	for (const { code } of LANGUAGES) {
		const written = await done(code);
		for (const page of ['home', 'downloads', 'guides', 'features', 'tour', 'docs', 'tests', 'brand', 'legal', 'licence', 'credits'] as const) expect(`${code} ${page} ${await offers(code, page)}`).toBe(`${code} ${page} ${written.includes(page)}`);
	}
});

export type { Messages, PageId };
