import { expect, test } from 'bun:test';
import { typo } from '../src/lib/i18n.ts';
import { forms } from '../src/lib/lang/plural.ts';
import { pieces } from '../src/lib/lang/segment.ts';

const NBSP = ' ';

test('French keeps its double signs and its guillemets with the word before', () => {
	expect(typo('Prêt : oui ?', 'fr')).toBe(`Prêt${NBSP}: oui${NBSP}?`);
	expect(typo('un « mot »', 'fr')).toBe(`un «${NBSP}mot${NBSP}»`);
	expect(typo('Écoutez-le', 'fr')).toBe('Écoutez-⁠le');
	expect(typo('39 dB', 'fr')).toBe(`39${NBSP}dB`);
});

test('German and Danish quote the way their readers do', () => {
	expect(typo('das "Wort"', 'de')).toBe('das „Wort“');
	expect(typo('z. B. so', 'de')).toBe(`z.${NBSP}B. so`);
	expect(typo('ordet "lyd"', 'da')).toBe('ordet »lyd«');
	expect(typo('f.eks. så', 'da')).toBe('f.eks. så');
	expect(typo("l'ami", 'it')).toBe('l’ami');
});

test('Chinese gets its own punctuation and no space between its characters', () => {
	expect(typo('先选择麦克风,然后说话.', 'zh')).toBe('先选择麦克风，然后说话。');
	expect(typo('声音 控制', 'zh')).toBe('声音控制');
	expect(typo('用 OpenStentor 控制', 'zh')).toBe('用 OpenStentor 控制');
	expect(typo('点击"开始"', 'zh')).toBe('点击“开始”');
	expect(typo('提示:准备好了', 'zh')).toBe('提示：准备好了');
});

test('Russian sets its dashes with a space that does not break, and keeps short words with the next one', () => {
	expect(typo('Звук - это всё', 'ru')).toBe(`Звук${NBSP}— это всё`);
	expect(typo('Он в доме', 'ru')).toBe(`Он в${NBSP}доме`);
	expect(typo('нажмите "Пуск"', 'ru')).toBe('нажмите «Пуск»');
});

test('English and the others keep a number with its unit', () => {
	expect(typo('gain of 39 dB', 'en')).toBe(`gain of 39${NBSP}dB`);
	expect(typo('44 kHz', 'es')).toBe(`44${NBSP}kHz`);
});

test('every rule can be applied twice without changing the text again', () => {
	const samples = ['Prêt : oui ? « ça » 39 dB', 'z. B. "Wort" und \'x\'', '先选择,然后说话. "好"', 'Звук - это "всё" в доме', 'f.eks. "lyd"', "l'ami 12 MB"];
	for (const code of ['en', 'fr', 'de', 'nl', 'it', 'es', 'zh', 'ru', 'da']) {
		for (const sample of samples) {
			const once = typo(sample, code);
			expect(typo(once, code)).toBe(once);
		}
	}
});

test('a Chinese headline breaks into words, and others at their spaces', () => {
	expect(pieces('Say it like you mean it.')).toEqual(['Say', 'it', 'like', 'you', 'mean', 'it.']);
	const found = pieces('声音控制，一目了然。');
	expect(found.length).toBeGreaterThan(2);
	expect(found.join('')).toBe('声音控制，一目了然。');
	expect(found.every((piece) => !/^[，。]/.test(piece))).toBe(true);
});

test('a plural follows the rule of its language', () => {
	const words = { one: 'один', few: 'два', many: 'пять', other: 'другой' };
	expect(forms('ru', 1, words)).toBe('один');
	expect(forms('ru', 3, words)).toBe('два');
	expect(forms('ru', 5, words)).toBe('пять');
	expect(forms('en', 5, { one: 'file', other: 'files' })).toBe('files');
});
