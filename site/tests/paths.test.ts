import { expect, test } from 'bun:test';
import { slashed } from '../src/lib/paths.ts';

test('an address of a page gets its final slash', () => {
	expect(slashed('/features')).toBe('/features/');
	expect(slashed('/fr')).toBe('/fr/');
	expect(slashed('/docs/protocol/values')).toBe('/docs/protocol/values/');
	expect(slashed('/preview/guides/a-b')).toBe('/preview/guides/a-b/');
});

test('what has it already, and the files, stay as they are', () => {
	expect(slashed('/')).toBe('/');
	expect(slashed('')).toBe('/');
	expect(slashed('/features/')).toBe('/features/');
	expect(slashed('/icon.svg')).toBe('/icon.svg');
	expect(slashed('/licences.txt')).toBe('/licences.txt');
	expect(slashed('/search.json')).toBe('/search.json');
});

test('the slash goes before the search and the anchor', () => {
	expect(slashed('/docs#top')).toBe('/docs/#top');
	expect(slashed('/docs?q=a#top')).toBe('/docs/?q=a#top');
	expect(slashed('/docs/#top')).toBe('/docs/#top');
});
