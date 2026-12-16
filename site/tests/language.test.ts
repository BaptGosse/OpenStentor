import { expect, test } from 'bun:test';
import { CHOOSE, HOMES, inline } from '../src/lib/language.ts';

type Choose = (path: string, stored: string | null, preferred: string[], inside: boolean, homes: Record<string, string>) => string | null;
const choose = new Function(`return ${CHOOSE}`)() as Choose;
const visit = (stored: string | null, preferred: string[], inside = false, path = '/') => choose(path, stored, preferred, inside, HOMES);

test('a first visit goes to the language of the browser when the site has it', () => {
	expect(visit(null, ['fr'])).toBe('/fr/');
	expect(visit(null, ['fr-CA', 'en'])).toBe('/fr/');
	expect(visit(null, ['FR'])).toBe('/fr/');
});

test('English is the default: another language, none, or English first', () => {
	expect(visit(null, ['de'])).toBeNull();
	expect(visit(null, [])).toBeNull();
	expect(visit(null, ['en-GB', 'fr'])).toBeNull();
	expect(visit(null, ['de', 'fr'])).toBe('/fr/');
});

test('a choice made by hand wins over the browser', () => {
	expect(visit('en', ['fr'])).toBeNull();
	expect(visit('fr', ['en'])).toBe('/fr/');
	expect(visit('fr', [], true)).toBe('/fr/');
});

test('a choice that the site cannot honour is ignored', () => {
	expect(visit('de', ['fr'])).toBe('/fr/');
	expect(visit('constructor', [])).toBeNull();
	expect(visit('', ['fr'])).toBe('/fr/');
});

test('a click inside the site is not a first visit', () => {
	expect(visit(null, ['fr'], true)).toBeNull();
});

test('an address that names a language, or a page, is respected', () => {
	expect(visit(null, ['fr'], false, '/fr/')).toBeNull();
	expect(visit('fr', ['fr'], false, '/guides/')).toBeNull();
	expect(visit('fr', ['fr'], false, '/features/')).toBeNull();
});

test('under a preview path the home page is that path', () => {
	const homes = { en: '/preview/', fr: '/preview/fr/' };
	expect(choose('/preview/', null, ['fr'], false, homes)).toBe('/preview/fr/');
	expect(choose('/', null, ['fr'], false, homes)).toBeNull();
});

test('the script of the head is small, one statement and carries no end of script element', () => {
	const script = inline(HOMES);
	expect(script.length).toBeLessThan(700);
	expect(script).not.toContain('\n');
	expect(script).not.toContain('</');
	expect(() => new Function(script)).not.toThrow();
});

test('the script reads the browser, the storage and the referrer, then replaces the page', () => {
	const run = (stored: string | null, languages: string[], referrer: string, search = '', hash = '') => {
		const moved: string[] = [];
		const location = { pathname: '/', origin: 'https://site.test', search, hash, replace: (to: string) => moved.push(to) };
		new Function('location', 'localStorage', 'navigator', 'document', inline(HOMES))(location, { getItem: () => stored }, { languages }, { referrer });
		return moved;
	};
	expect(run(null, ['fr'], '', '?a=1', '#b')).toEqual(['/fr/?a=1#b']);
	expect(run(null, ['fr'], 'https://other.test/page')).toEqual(['/fr/']);
	expect(run(null, ['fr'], 'https://site.test/features/')).toEqual([]);
	expect(run('en', ['fr'], '')).toEqual([]);
	expect(run(null, ['en'], '')).toEqual([]);
});

test('without storage the first visit still follows the browser, and nothing breaks', () => {
	const moved: string[] = [];
	const location = { pathname: '/', origin: 'https://site.test', search: '', hash: '', replace: (to: string) => moved.push(to) };
	const broken = { getItem: () => { throw new Error('denied'); } };
	new Function('location', 'localStorage', 'navigator', 'document', inline(HOMES))(location, broken, { languages: ['fr'] }, { referrer: '' });
	expect(moved).toEqual(['/fr/']);
});
