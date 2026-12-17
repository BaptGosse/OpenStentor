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
	path?: string;
	search?: string;
	hash?: string;
	data?: Record<string, string>;
	/** What an earlier page left for this one in session storage. */
	left?: string;
	/** How the browser says the visit began. */
	type?: string;
	state?: object | null;
	now?: number;
}

function visit({ stored = {}, refused = false, dark = false, languages = [], path = '/', search = '', hash = '', data = { base: '', offered: 'fr,de' }, left, type = 'navigate', state = null, now = 1_000_000 }: Visit) {
	const moved: string[] = [];
	const asked: string[] = [];
	const replaced: unknown[] = [];
	const session = new Map<string, string>(left === undefined ? [] : [['site-arrival', left]]);
	const root = { dataset: {} as Record<string, string>, removeAttribute: (name: string) => void (name === 'data-theme' && delete root.dataset['theme']) };
	const meta = (attributes: Record<string, string>) => ({ attributes, getAttribute: (name: string) => attributes[name] ?? null, setAttribute: (name: string, value: string) => void (attributes[name] = value) });
	const scheme = meta({ content: 'light dark' });
	const bars = [meta({ media: '(prefers-color-scheme: light)', content: '#ffffff' }), meta({ media: '(prefers-color-scheme: dark)', content: '#17171b' })];
	let read: ((changes: { addedNodes: object[] }[]) => void) | undefined;
	const document = {
		currentScript: { dataset: data },
		documentElement: root,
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
	const tab = {
		getItem(key: string) {
			if (refused) throw new Error('denied');
			return session.get(key) ?? null;
		},
		setItem(key: string, value: string) {
			if (refused) throw new Error('denied');
			session.set(key, value);
		},
		removeItem(key: string) {
			if (refused) throw new Error('denied');
			session.delete(key);
		}
	};
	class MutationObserver {
		constructor(call: typeof read) {
			read = call;
		}
		observe() {}
		disconnect() {}
	}
	const location = {
		pathname: path,
		origin: 'https://site.test',
		search,
		hash,
		toString: () => `https://site.test${path}${search}${hash}`,
		replace: (to: URL) => void moved.push(to.pathname + to.search + to.hash)
	};
	const history = { state, replaceState: (value: unknown) => void replaced.push(value) };
	const performance = { getEntriesByType: () => [{ type }] };
	const clock = { now: () => now };
	const globals = {
		document,
		location,
		history,
		performance,
		Date: clock,
		navigator: { languages },
		window: { localStorage: store, sessionStorage: tab, name: '' },
		sessionStorage: tab,
		matchMedia: () => ({ matches: dark }),
		MutationObserver,
		addEventListener: () => undefined
	};
	new Function(...Object.keys(globals), text)(...Object.values(globals));
	/** The condition of a dark picture, once the page has been read. */
	const media = (own: string) => {
		const node = { nodeName: 'SOURCE', dataset: { night: own }, media: 'as written' };
		read?.([{ addedNodes: [{ nodeName: '#text' }, node] }]);
		return node.media;
	};
	return { moved, asked, replaced, session, arrival: root.dataset['arrival'], theme: root.dataset['theme'], scheme: scheme.attributes['content'], bars: bars.map(({ attributes }) => attributes['content']), media };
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

test('every neutral page leads to the language of the visitor: the choice first, then the browser, then English', () => {
	const run = (visited: Visit) => visit(visited).moved;
	expect(run({ languages: ['fr-FR'], search: '?a=1', hash: '#b' })).toEqual(['/fr/?a=1#b']);
	expect(run({ languages: ['de-AT', 'fr'] })).toEqual(['/de/']);
	expect(run({ languages: ['zh-TW'], data: { base: '', offered: 'fr,zh' } })).toEqual(['/zh/']);
	expect(run({ languages: ['fr'], stored: { 'site-language': 'en' } })).toEqual([]);
	expect(run({ languages: ['en'], stored: { 'site-language': 'de' } })).toEqual(['/de/']);
	expect(run({ languages: ['en-GB'] })).toEqual([]);
	expect(run({ languages: ['en-US', 'fr'] })).toEqual([]);
	expect(run({ languages: [], data: { base: '', offered: 'fr' } })).toEqual([]);
});

test('a page leaves for the address it has in the language, with its query and its anchor', () => {
	const run = (visited: Visit) => visit(visited).moved;
	expect(run({ languages: ['fr'], path: '/features/', data: { base: '', offered: 'fr,de' } })).toEqual(['/fr/features/']);
	expect(run({ languages: ['de'], path: '/docs/overview/', hash: '#a', data: { base: '', offered: 'fr,de' } })).toEqual(['/de/docs/overview/#a']);
	const guide = { base: '', offered: 'fr:guides/installer-sous-linux/,de:guides/linux-installieren/,es' };
	expect(run({ languages: ['fr'], path: '/guides/install-linux/', search: '?x=1', data: guide })).toEqual(['/fr/guides/installer-sous-linux/?x=1']);
	expect(run({ languages: ['de'], path: '/guides/install-linux/', data: guide })).toEqual(['/de/guides/linux-installieren/']);
	expect(run({ languages: ['es'], path: '/guides/install-linux/', data: guide })).toEqual(['/es/guides/install-linux/']);
	expect(run({ languages: ['fr'], path: '/preview/features/', data: { base: '/preview', offered: 'fr' } })).toEqual(['/preview/fr/features/']);
	expect(run({ languages: ['fr'], path: '/preview/', data: { base: '/preview', offered: 'fr' } })).toEqual(['/preview/fr/']);
});

test('a language that lacks the page keeps the English one, chosen or not, and the other addresses are left alone', () => {
	const run = (visited: Visit) => visit(visited).moved;
	expect(run({ languages: ['de'], stored: { 'site-language': 'fr' }, path: '/features/', data: { base: '', offered: 'de' } })).toEqual([]);
	expect(run({ languages: ['it'], path: '/features/', data: { base: '', offered: 'de' } })).toEqual([]);
	expect(run({ languages: ['fr'], path: '/fr/', data: { base: '' } })).toEqual([]);
	expect(run({ languages: ['fr'], path: '/fr/guides/x/', data: { base: '', offered: '' } })).toEqual([]);
	expect(run({ languages: ['fr'], path: '/nothing/', data: { base: '', offered: 'fr', missing: '1' } })).toEqual([]);
});

test('the visit that the redirection hides is handed to the page it leads to, once', () => {
	const sent = visit({ languages: ['fr'], path: '/guides/', type: 'reload', state: { 'sveltekit:history': { historyIndex: 4 } }, now: 5000 });
	expect(JSON.parse(sent.session.get('site-arrival') ?? 'null')).toEqual(['/fr/guides/', 'reload', { 'sveltekit:history': { historyIndex: 4 } }, 5000]);
	const given = (left: string, path = '/fr/', now = 6000) => visit({ path, left, now, data: { base: '' } });
	const left = JSON.stringify(['/fr/', 'back_forward', { 'sveltekit:history': { historyIndex: 9 } }, 5000]);
	const arrived = given(left);
	expect([arrived.arrival, arrived.replaced]).toEqual(['back_forward', [{ 'sveltekit:history': { historyIndex: 9 } }]]);
	expect(arrived.session.has('site-arrival')).toBe(false);
	const plain = given(JSON.stringify(['/fr/', 'navigate', null, 5000]));
	expect([plain.arrival, plain.replaced]).toEqual(['navigate', []]);
	for (const other of [given(left, '/de/'), given(left, '/fr/', 5000 + 9000)]) expect([other.arrival, other.replaced, other.session.has('site-arrival')]).toEqual([undefined, [], false]);
	expect(visit({ data: { base: '' } }).arrival).toBeUndefined();
});

test('a browser that keeps nothing still leads to the language, and the page is not held back by what it cannot hand over', () => {
	const page = visit({ refused: true, languages: ['fr'], path: '/features/' });
	expect(page.moved).toEqual(['/fr/features/']);
	expect(page.session.size).toBe(0);
});
