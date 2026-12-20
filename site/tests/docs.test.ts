import { expect, mock, test } from 'bun:test';
import { source } from '../src/lib/config.ts';
import { DOCS } from '../src/lib/docs.ts';
import { CODES, DEFAULT, language } from '../src/lib/lang/languages.ts';
import { render } from '../src/lib/server/markdown.ts';
import { messagesOf } from '../src/lib/server/messages.ts';
import { parity, sinceSays, whereSays } from '../src/lib/server/parity.ts';

mock.module('$app/paths', () => ({ resolve: (path: string) => `/${path.replace(/^\//, '')}` }));
const { docs, linker } = await import('../src/lib/server/docs.ts');

const none = (href: string) => href;

test('a translated page keeps the anchors of the English page, one title for one', () => {
	const model = render('# One\n\n## First thing\n\n### Second thing\n\n## First thing\n', none);
	expect(model.headings.map((heading) => heading.id)).toEqual(['one', 'first-thing', 'second-thing', 'first-thing-1']);
	const translated = render('# Un\n\n## Première chose\n\n### Deuxième chose\n\n## Première chose\n', none, { ids: model.headings.map((heading) => heading.id) });
	expect(translated.headings.map((heading) => heading.id)).toEqual(model.headings.map((heading) => heading.id));
	expect(translated.html).toContain('<h2 id="first-thing"><a href="#first-thing">Première chose</a></h2>');
});

test('a translated page with another number of titles is a build error that says so', () => {
	const ids = ['a', 'b', 'c'];
	expect(() => render('# A\n\n## B\n', none, { ids })).toThrow(/2 titles and its model has 3/);
	expect(() => render('# A\n\n## B\n\n## C\n\n## D\n', none, { ids })).toThrow(/4 titles/);
});

test('the typography of a language sets the words and never the code', () => {
	const french = language('fr').typo;
	const page = render('Voulez-vous : "oui" ? Tapez `a : b` ici.\n\n```sh\necho "a : b" ?\n```\n\n| Colonne |\n|---|\n| 5 dB : oui |\n', none, { typeset: french });
	expect(page.html).toContain('Voulez-vous\u00a0: &quot;oui&quot;\u00a0?');
	expect(page.html).toContain('<code>a : b</code>');
	expect(page.html).toContain('echo &quot;a : b&quot; ?');
	expect(page.html).toContain('5\u00a0dB\u00a0: oui');
	const chinese = render('安装 OpenStentor , 然后 `a , b` 运行。', none, { typeset: language('zh').typo });
	expect(chinese.html).toContain('<code>a , b</code>');
});

test('every language has the three pages of the help, with as many titles as the English ones', () => {
	const model = docs(DEFAULT).map((page) => page.headings.map((heading) => heading.id));
	expect(model.length).toBe(DOCS.length);
	for (const code of CODES) {
		const pages = docs(code, 'x', 'Table');
		expect(pages.map((page) => page.slug)).toEqual([...DOCS]);
		expect(pages.map((page) => page.headings.map((heading) => heading.id))).toEqual(model);
		for (const page of pages) expect(page.title.length).toBeGreaterThan(3);
	}
});

test('a link of a page leads to the same language, a file of the repository is said to be in English, and the old pages go to the file', () => {
	const open = source(true);
	const fr = linker('docs/install.md', 'fr', 'en anglais', open);
	expect(fr('platforms.md')).toBe('/fr/docs/platforms/');
	expect(fr('platforms.md#windows')).toBe('/fr/docs/platforms/#windows');
	expect(fr('feature-parity.md')).toBe('/fr/features/');
	expect(fr('tests/05-channels.md')).toBe('/fr/tests/');
	expect(fr('reference-values.md#x')).toEqual({ href: 'https://github.com/BaptGosse/OpenStentor/blob/main/docs/reference-values.md#x', note: 'en anglais' });
	expect(fr('#freeze-protection')).toBe('#freeze-protection');
	expect(linker('docs/install.md', 'en', '', open)('reference-values.md')).toBe('https://github.com/BaptGosse/OpenStentor/blob/main/docs/reference-values.md');
	expect(linker('docs/install.md', 'de', 'auf Englisch', source(false))('reference-values.md')).toBeNull();
});

test('the codes of the features table are said in words in every language, and an unknown code stops the build', async () => {
	for (const code of CODES) {
		const { features } = await messagesOf(code);
		const places = ['console', 'app', 'both', 'none', 'state tree', 'console, app', 'none (help article)'].map((value) => whereSays(value, features));
		expect(new Set(places).size).toBe(places.length);
		for (const value of ['1.0.0', '-', 'Duo launch', 'app 2.0.110', '1.8.0 beta', '1.6.3 (final 1.6.5)', '1.4.4 persistent', '1.0.0 (more control 1.0.9)', '1.3.4 / 1.4.4', '1.0.7, 1.6.4']) expect(typeof sinceSays(value, features)).toBe('string');
		expect(sinceSays('1.6.3 (final 1.6.5)', features)).toContain('1.6.5');
		expect(sinceSays('-', features)).toBe('');
		expect(() => whereSays('somewhere', features)).toThrow();
		expect(() => sinceSays('soon', features)).toThrow();
		const { groups } = parity(code, features);
		expect(groups.length).toBe(16);
		expect(groups.flatMap((group) => group.features).length).toBe(189);
		expect(groups.map((group) => group.id)).toContain('smart-pads-all-types');
	}
});
