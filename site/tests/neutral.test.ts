import { expect, test } from 'bun:test';
import { LANGUAGES } from '../src/lib/lang/languages.ts';
import { addressIn, named, neutralLink, neutralOf, tell } from '../src/lib/lang/neutral.ts';

const home = { en: '/', fr: '/fr/', de: '/de/', zh: '/zh/' };
const guide = { en: '/guides/install-linux/', fr: '/fr/guides/installer-sous-linux/', de: '/de/guides/linux-installieren/', zh: '/zh/guides/install-linux/' };

test('what the script is told names each language, and gives an address only where it is not the English one behind the code', () => {
	expect(tell(home)).toBe('fr,de,zh');
	expect(tell(guide)).toBe('fr:guides/installer-sous-linux/,de:guides/linux-installieren/,zh');
	expect(tell({ en: '/features/' })).toBe('');
	expect(named('fr:guides/a/,de,zh')).toEqual(['fr', 'de', 'zh']);
	expect(named('')).toEqual([]);
});

test('the address that the script rebuilds is the one it was told from', () => {
	for (const pages of [home, guide]) {
		const told = tell(pages);
		const here = pages.en.slice(1);
		for (const code of named(told)) expect(addressIn(told, code, here)).toBe(pages[code as keyof typeof pages]);
	}
});

test('the bar shows the neutral address only when it would show this page to this visitor', () => {
	const of = (code: string, remembered: string | null, preferences: string[], alternates: Record<string, string> | undefined = guide) => neutralOf(code, alternates, remembered, preferences, LANGUAGES);
	expect(of('fr', null, ['fr-FR'])).toBe('/guides/install-linux/');
	expect(of('de', 'de', ['fr'])).toBe('/guides/install-linux/');
	expect(of('de', null, ['fr'])).toBeNull();
	expect(of('de', 'en', ['de'])).toBeNull();
	expect(of('fr', 'de', ['fr'])).toBeNull();
	expect(of('zh', null, ['zh-TW'])).toBe('/guides/install-linux/');
	expect(of('en', null, ['en'])).toBeNull();
	expect(of('fr', null, ['fr'], {})).toBeNull();
});

test('a language that has the page but not the one the visitor chose keeps its own address', () => {
	expect(neutralOf('de', { en: '/features/', de: '/de/features/' }, 'fr', ['de'], LANGUAGES)).toBeNull();
	expect(neutralOf('de', { en: '/features/', de: '/de/features/' }, null, ['de'], LANGUAGES)).toBe('/features/');
});

test('a link to a page of the language says its neutral address, and the others stay', () => {
	const own = { '/fr/guides/installer-sous-linux/': '/guides/install-linux/', '/fr/mentions-legales/': '/legal/' };
	expect(neutralLink('/fr/', 'fr', own)).toBe('/');
	expect(neutralLink('/fr/features/', 'fr', own)).toBe('/features/');
	expect(neutralLink('/fr/guides/installer-sous-linux/', 'fr', own)).toBe('/guides/install-linux/');
	expect(neutralLink('/fr/mentions-legales/', 'fr', own)).toBe('/legal/');
	expect(neutralLink('/de/features/', 'fr', own)).toBeNull();
	expect(neutralLink('/licences.txt', 'fr', own)).toBeNull();
	expect(neutralLink('/features/', 'en', {})).toBeNull();
});
