import { expect, test } from 'bun:test';
import { script } from '../campaign/language.ts';

const text = await Bun.file(new URL('../src/lib/lang/inline.txt', import.meta.url)).text();

/** What the script of the head finds in a browser, and what it does there. */
interface Visit {
	stored?: Record<string, string>;
	/** Storage refuses to be read, as some browsers and settings make it. */
	refused?: boolean;
	dark?: boolean;
	languages?: string[];
	referrer?: string;
	path?: string;
	search?: string;
	hash?: string;
	data?: Record<string, string>;
}

function visit({ stored = {}, refused = false, dark = false, languages = [], referrer = '', path = '/', search = '', hash = '', data = { base: '', offered: 'fr,de' } }: Visit) {
	const moved: string[] = [];
	const asked: string[] = [];
	const root = { dataset: {} as Record<string, string>, removeAttribute: (name: string) => void (name === 'data-theme' && delete root.dataset['theme']) };
	const meta = (attributes: Record<string, string>) => ({ attributes, getAttribute: (name: string) => attributes[name] ?? null, setAttribute: (name: string, value: string) => void (attributes[name] = value) });
	const scheme = meta({ content: 'light dark' });
	const bars = [meta({ media: '(prefers-color-scheme: light)', content: '#ffffff' }), meta({ media: '(prefers-color-scheme: dark)', content: '#17171b' })];
	let read: ((changes: { addedNodes: object[] }[]) => void) | undefined;
	const document = {
		currentScript: { dataset: data },
		documentElement: root,
		referrer,
		querySelector: () => scheme,
		querySelectorAll: () => bars,
		createElement: () => ({}),
		head: { append: ({ href }: { href: string }) => asked.push(href) }
	};
	const store = {
		getItem(key: string) {
			if (refused) throw new Error('denied');
			return stored[key] ?? null;
		}
	};
	class MutationObserver {
		constructor(call: typeof read) {
			read = call;
		}
		observe() {}
		disconnect() {}
	}
	const location = { pathname: path, origin: 'https://site.test', search, hash, replace: (to: string) => void moved.push(to) };
	const globals = { document, location, navigator: { languages }, window: { localStorage: store, sessionStorage: store, name: '' }, matchMedia: () => ({ matches: dark }), MutationObserver, addEventListener: () => undefined };
	new Function(...Object.keys(globals), text)(...Object.values(globals));
	/** The condition of a dark picture, once the page has been read. */
	const media = (own: string) => {
		const node = { nodeName: 'SOURCE', dataset: { night: own }, media: 'as written' };
		read?.([{ addedNodes: [{ nodeName: '#text' }, node] }]);
		return node.media;
	};
	return { moved, asked, theme: root.dataset['theme'], scheme: scheme.attributes['content'], bars: bars.map(({ attributes }) => attributes['content']), media };
}

test('the script of the head is made from the modules of the site', () => {
	expect(text).toBe(script());
});

test('it is small, closes nothing and can be read by a browser', () => {
	expect(Buffer.from(Bun.gzipSync(Buffer.from(text))).length).toBeLessThan(1800);
	expect(text).not.toContain('</');
	expect(() => new Function(text)).not.toThrow();
});

test('without a choice the page keeps following the computer', () => {
	for (const dark of [true, false]) {
		const page = visit({ dark });
		expect(page.theme).toBeUndefined();
		expect(page.scheme).toBe('light dark');
		expect(page.bars).toEqual(['#ffffff', '#17171b']);
		expect(page.media('')).toBe('as written');
	}
});

test('a chosen theme is on the page before it is painted: its colours, its controls, the bar of the browser and its pictures', () => {
	const dark = visit({ stored: { 'site-theme': 'dark' }, path: '/guides/', data: { base: '' } });
	expect([dark.theme, dark.scheme, ...dark.bars]).toEqual(['dark', 'dark', '#17171b', '#17171b']);
	expect([dark.media(''), dark.media('(max-width: 44rem)')]).toEqual(['(min-width: 0)', '(min-width: 0) and (max-width: 44rem)']);
	const light = visit({ stored: { 'site-theme': 'light' }, dark: true });
	expect([light.theme, light.scheme, ...light.bars]).toEqual(['light', 'light', '#ffffff', '#ffffff']);
	expect(light.media('')).toBe('(max-width: 0)');
});

test('the first picture is asked for once, in the theme of the page', () => {
	const data = { base: '', offered: '', opening: '/stills/opening.webp' };
	const asked = (visited: Visit) => visit({ data, ...visited }).asked;
	expect(asked({})).toEqual(['/stills/opening.webp']);
	expect(asked({ dark: true })).toEqual(['/stills/opening-dark.webp']);
	expect(asked({ dark: true, stored: { 'site-theme': 'light' } })).toEqual(['/stills/opening.webp']);
	expect(asked({ stored: { 'site-theme': 'dark' } })).toEqual(['/stills/opening-dark.webp']);
	expect(visit({ data: { base: '' } }).asked).toEqual([]);
});

test('a visitor who leaves for another language asks for no picture', () => {
	const page = visit({ languages: ['fr'], data: { base: '', offered: 'fr', opening: '/stills/opening.webp' } });
	expect(page.moved).toEqual(['/fr/']);
	expect(page.asked).toEqual([]);
});

test('a browser that refuses storage gets the theme of the computer and its language', () => {
	const page = visit({ refused: true, dark: true, languages: ['de'] });
	expect(page.theme).toBeUndefined();
	expect(page.moved).toEqual(['/de/']);
});

test('it sends a first visit to the language of the browser, and leaves a click inside the site, a choice and the other addresses alone', () => {
	const run = (visited: Visit) => visit(visited).moved;
	expect(run({ languages: ['fr-FR'], search: '?a=1', hash: '#b' })).toEqual(['/fr/?a=1#b']);
	expect(run({ languages: ['de-AT', 'fr'], referrer: 'https://other.test/page' })).toEqual(['/de/']);
	expect(run({ languages: ['fr'], referrer: 'https://site.test/features/' })).toEqual([]);
	expect(run({ languages: ['fr'], stored: { 'site-language': 'en' } })).toEqual([]);
	expect(run({ languages: ['en'], stored: { 'site-language': 'de' }, referrer: 'https://site.test/features/' })).toEqual(['/de/']);
	expect(run({ languages: ['en-GB'] })).toEqual([]);
	expect(run({ languages: ['fr'], path: '/fr/' })).toEqual([]);
	expect(run({ languages: ['fr'], path: '/guides/' })).toEqual([]);
});
