import { expect, test } from 'bun:test';
import { chooseLanguage, matches } from '../src/lib/lang/choose.ts';
import { LANGUAGES } from '../src/lib/lang/languages.ts';

const offered = ['fr', 'de', 'zh', 'ru'];
const pick = (preferences: string[], remembered: string | null = null, live = offered) => chooseLanguage(preferences, live, remembered, LANGUAGES);

test('a browser in a language of the site gets that language', () => {
	expect(pick(['fr-FR', 'fr'])).toBe('fr');
	expect(pick(['de-AT'])).toBe('de');
	expect(pick(['de-CH', 'en'])).toBe('de');
	expect(pick(['ru'])).toBe('ru');
});

test('Simplified Chinese serves every Chinese reader, the Traditional one included, until they choose otherwise', () => {
	expect(pick(['zh-CN'])).toBe('zh');
	expect(pick(['zh-SG'])).toBe('zh');
	expect(pick(['zh'])).toBe('zh');
	expect(pick(['zh-Hans-CN'])).toBe('zh');
	expect(pick(['zh-TW'])).toBe('zh');
	expect(pick(['zh-HK'])).toBe('zh');
	expect(pick(['zh-Hant'])).toBe('zh');
	expect(pick(['zh-TW', 'zh-HK', 'fr-CA'])).toBe('zh');
	expect(pick(['zh-TW', 'de'])).toBe('zh');
	expect(pick(['zh-TW'], 'en')).toBe('en');
});

test('the first language of the list that the site offers wins', () => {
	expect(pick(['es', 'it', 'de', 'fr'])).toBe('de');
	expect(pick(['en-US', 'fr'])).toBe('en');
	expect(pick(['en-GB', 'de'])).toBe('en');
});

test('a language that is not finished is not chosen', () => {
	expect(pick(['nl'], null, ['fr'])).toBe('en');
	expect(pick(['nl', 'fr'], null, ['fr'])).toBe('fr');
});

test('English is the answer without any preference', () => {
	expect(pick([])).toBe('en');
	expect(pick(['ja', 'ko'])).toBe('en');
	expect(pick([''])).toBe('en');
});

test('a choice made in the menu wins over the browser, English too', () => {
	expect(pick(['fr'], 'de')).toBe('de');
	expect(pick(['fr'], 'en')).toBe('en');
	expect(pick(['de'], 'fr')).toBe('fr');
});

test('a choice of a language that lacks the page leads to English, a choice of a language the site no longer knows is forgotten', () => {
	expect(pick(['fr'], 'es')).toBe('en');
	expect(pick(['de'], 'fr', ['de'])).toBe('en');
	expect(pick(['fr'], 'xx')).toBe('fr');
	expect(pick([], 'xx')).toBe('en');
});

test('a tag names a language by its first part, in any case, with a dash or an underscore', () => {
	expect(matches({ code: 'de' }, 'DE-at')).toBe(true);
	expect(matches({ code: 'de' }, 'de_CH')).toBe(true);
	expect(matches({ code: 'de' }, 'deu')).toBe(false);
	expect(matches({ code: 'zh' }, 'zh-tw')).toBe(true);
});
