import { readFileSync } from 'node:fs';
import { expect, test } from 'bun:test';
import { CODES } from '../src/lib/lang/languages.ts';
import { messagesOf } from '../src/lib/server/messages.ts';
import { DARK_GROUND } from '../src/lib/studio/ground.ts';
import { chooseTheme, isDark, NIGHT, nightly, THEMES } from '../src/lib/theme.ts';

test('only a theme of the switch is read back, anything else follows the computer', () => {
	expect(chooseTheme('light')).toBe('light');
	expect(chooseTheme('dark')).toBe('dark');
	for (const value of ['system', '', 'DARK', 'constructor', null, undefined]) expect(chooseTheme(value)).toBe('system');
});

test('a choice wins over the computer, in both senses', () => {
	expect(isDark('system', true)).toBe(true);
	expect(isDark('system', false)).toBe(false);
	expect(isDark('light', true)).toBe(false);
	expect(isDark('dark', false)).toBe(true);
});

test('the dark pictures are chosen by the same rule, and keep their own condition', () => {
	expect(nightly('system')).toBe(NIGHT);
	expect(nightly('system', '(max-width: 44rem)')).toBe(`${NIGHT} and (max-width: 44rem)`);
	expect(nightly('light', '(max-width: 44rem)')).toBe('(max-width: 0) and (max-width: 44rem)');
	expect(nightly('dark')).toBe('(min-width: 0)');
});

test('every language names the switch and its three themes, one short word each', async () => {
	for (const code of CODES) {
		const { theme, themes } = (await messagesOf(code)).chrome;
		const words = [theme, ...THEMES.map((name) => themes[name])];
		for (const word of words) expect(word).toMatch(/^\p{Lu}?\p{L}{1,11}$/u);
		expect(new Set(words.slice(1)).size).toBe(3);
	}
});

test('the dark pictures are made for the ground they stand on', () => {
	const hex = /--stage: light-dark\([^,]+(?:\([^)]*\))?, #(\w{6})\)/.exec(readFileSync('src/app.css', 'utf8'))?.[1];
	expect(hex).toBe(DARK_GROUND.map((value) => value.toString(16).padStart(2, '0')).join(''));
});

/** Contrast of two colours, as WCAG 2 counts it. */
function contrast(a: string, b: string): number {
	const light = (hex: string) =>
		[1, 3, 5]
			.map((at) => parseInt(hex.slice(at, at + 2), 16) / 255)
			.map((value) => (value <= 0.04045 ? value / 12.92 : ((value + 0.055) / 1.055) ** 2.4))
			.reduce((sum, value, k) => sum + value * ([0.2126, 0.7152, 0.0722][k] ?? 0), 0);
	const [high = 0, low = 0] = [light(a), light(b)].toSorted((x, y) => y - x);
	return (high + 0.05) / (low + 0.05);
}

test('the colours of the pages keep their contrast in both themes', () => {
	const css = readFileSync('src/app.css', 'utf8') + readFileSync('../assets/logo/tokens.css', 'utf8');
	const value = (name: string, dark: boolean): string => {
		const found = new RegExp(`--${name}: ([^;]+);`).exec(css)?.[1] ?? '';
		const pair = /^light-dark\((.+?), (.+)\)$/.exec(found);
		const own = pair ? (pair[dark ? 2 : 1] ?? '') : found;
		const other = /^var\(--([\w-]+)\)$/.exec(own)?.[1];
		return other ? value(other, dark) : own;
	};
	for (const dark of [false, true]) {
		const on = (text: string, ground: string) => contrast(value(text, dark), value(ground, dark));
		for (const ground of ['ground', 'mist', 'stage']) {
			expect(on('ink', ground)).toBeGreaterThan(7);
			expect(on('ink-2', ground)).toBeGreaterThanOrEqual(4.5);
			expect(on('link', ground)).toBeGreaterThanOrEqual(4.5);
		}
		expect(on('quiet', 'stage')).toBeGreaterThanOrEqual(4.5);
		expect(on('quiet', 'ground')).toBeGreaterThanOrEqual(4.5);
		expect(contrast('#ffffff', value('action', dark))).toBeGreaterThanOrEqual(4.5);
		for (const ground of ['ground', 'stage']) expect(on('action', ground)).toBeGreaterThanOrEqual(3);
		expect(on('edge', 'ground')).toBeGreaterThanOrEqual(3);
	}
});
