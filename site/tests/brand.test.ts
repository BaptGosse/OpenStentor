import { existsSync, readdirSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import { crc32 } from 'node:zlib';
import { describe, expect, test } from 'bun:test';
import tokens from '../../assets/logo/tokens.json';
import { kit } from '../campaign/brand.ts';
import { CALM, ROLES, SOUND, valueOf } from '../src/lib/identity/colours.ts';
import { ARCHIVE, DRAWINGS, FILES, GUIDELINES, pngName, svgName, TOKENS, type Drawing } from '../src/lib/identity/kit.ts';
import { follow, pose, STOPS, TURNS } from '../src/lib/identity/turn.ts';
import { CODES, DEFAULT } from '../src/lib/lang/languages.ts';
import { load } from './support.ts';

const ROOT = join(import.meta.dir, '../..');
const source = (path: string) => readFileSync(join(ROOT, path));
const drawings = Object.keys(DRAWINGS) as Drawing[];

/** The files of an archive, read from its central directory, as any program reads them. */
function unzip(archive: Buffer): Map<string, Buffer> {
	const end = archive.lastIndexOf(Buffer.from('PK\u0005\u0006'));
	const found = new Map<string, Buffer>();
	let at = archive.readUInt32LE(end + 16);
	for (let i = 0; i < archive.readUInt16LE(end + 10); i++) {
		const [crc, size, name, offset] = [archive.readUInt32LE(at + 16), archive.readUInt32LE(at + 24), archive.readUInt16LE(at + 28), archive.readUInt32LE(at + 42)];
		const path = archive.toString('utf8', at + 46, at + 46 + name);
		const start = offset + 30 + archive.readUInt16LE(offset + 26) + archive.readUInt16LE(offset + 28);
		const bytes = archive.subarray(start, start + size);
		expect(crc32(bytes), path).toBe(crc);
		expect(found.has(path), path).toBe(false);
		found.set(path, bytes);
		at += 46 + name;
	}
	return found;
}

describe('the kit', () => {
	test('holds every drawing of assets/logo, the guidelines, the values and one archive', async () => {
		const made = await kit();
		expect([...made.keys()].sort()).toEqual([...FILES, ARCHIVE].sort());
		expect(drawings.map(svgName).sort()).toEqual(readdirSync(join(ROOT, 'assets/logo')).filter((name) => name.endsWith('.svg')).sort());
		for (const drawing of drawings) expect(Buffer.from(made.get(svgName(drawing)) ?? []).equals(source(`assets/logo/${svgName(drawing)}`)), drawing).toBe(true);
	});

	test('gives each picture the width its name says, on a transparent ground', async () => {
		const made = await kit();
		for (const drawing of drawings) {
			for (const width of DRAWINGS[drawing]) {
				const png = Buffer.from(made.get(pngName(drawing, width)) ?? []);
				expect(png.toString('latin1', 1, 4), drawing).toBe('PNG');
				expect(png.readUInt32BE(16), drawing).toBe(width);
				expect(png[25], `${drawing} has no transparency`).toBe(6);
			}
		}
	});

	test('puts everything in the archive once, with the terms, and nothing else', async () => {
		const made = await kit();
		const inside = unzip(Buffer.from(made.get(ARCHIVE) ?? []));
		const folder = ARCHIVE.replace('.zip', '');
		const names = [...inside.keys()].map((path) => path.split('/').at(-1) ?? '');
		expect(names.sort()).toEqual([...FILES, 'README.md', 'TRADEMARKS.md'].sort());
		for (const [path, bytes] of inside) {
			const name = path.split('/').at(-1) ?? '';
			expect(path.startsWith(`${folder}/`)).toBe(true);
			const model = name === 'TRADEMARKS.md' ? source(name) : name === 'README.md' ? source('assets/logo/README.md') : Buffer.from(made.get(name) ?? []);
			expect(bytes.equals(model), path).toBe(true);
		}
	});

	test('is the same each time it is made', async () => {
		const [first, second] = [await kit(), await kit()];
		for (const [name, bytes] of first) expect(Bun.hash(bytes), name).toBe(Bun.hash(second.get(name) ?? ''));
	});
});

describe('the colours', () => {
	const channel = (value: number) => (value <= 0.04045 ? value / 12.92 : ((value + 0.055) / 1.055) ** 2.4);
	const light = (hex: string) => [1, 3, 5].map((at) => channel(parseInt(hex.slice(at, at + 2), 16) / 255)).reduce((sum, value, i) => sum + value * ([0.2126, 0.7152, 0.0722][i] ?? 0), 0);
	const contrast = (a: string, b: string) => (Math.max(light(a), light(b)) + 0.05) / (Math.min(light(a), light(b)) + 0.05);

	test('are those of the tokens, all of them', () => {
		const css = source('assets/logo/tokens.css').toString();
		for (const id of [...CALM, ...SOUND]) expect(css).toContain(`--os-${id}: ${valueOf(id).toLowerCase()};`);
		expect([...CALM, ...SOUND].sort() as string[]).toEqual(Object.keys(tokens.color).filter((name) => name !== 'action').sort());
		expect(tokens.color.action).toBe(tokens.color.violet);
	});

	test('are said to be for what their contrast allows', () => {
		for (const id of SOUND) {
			const [paper, ink] = [contrast(valueOf(id), tokens.color.paper), contrast(valueOf(id), tokens.color.ink)];
			if (ROLES[id] === 'action') expect(paper, id).toBeGreaterThanOrEqual(4.5);
			else {
				expect(ink, id).toBeGreaterThanOrEqual(4.5);
				if (ROLES[id] === 'titles') expect(paper, id).toBeGreaterThanOrEqual(3);
				else expect(paper, id).toBeLessThan(3);
			}
		}
	});
});

describe('the turn', () => {
	const shown = (moment: number) => pose(moment).pieces.filter(({ d }) => d);
	const rgb = (hex: string) => `rgb(${[1, 3, 5].map((at) => parseInt(hex.slice(at, at + 2), 16)).join(' ')})`;

	test('shows the mark first and last, each bar once and in its colour', () => {
		for (const moment of [0, 4]) expect(shown(moment).map(({ fill }) => fill)).toEqual(tokens.bars.map(rgb));
		expect(pose(0).pieces.map(({ d }) => d)).toEqual(pose(4).pieces.map(({ d }) => d));
	});

	test('ends as the fifty bars of the Voice', () => {
		const bars = shown(STOPS - 1);
		expect(bars.length).toBe(50);
		expect(new Set(bars.map(({ fill }) => fill)).size).toBe(13);
		expect(pose(STOPS - 1).cap.radius).toBe(0);
	});

	test('never draws something that is not a number', () => {
		for (let moment = 0; moment <= STOPS - 1; moment += 0.05) for (const { d, fill } of pose(moment).pieces) expect(`${d}${fill}`).not.toMatch(/NaN|Infinity/);
	});

	test('follows the hand: back to the first sketch, then on, and the way back undoes the way on', () => {
		expect(TURNS.length).toBe(STOPS - 1);
		expect(follow(0, -180)).toBeCloseTo(0.5);
		expect(follow(0, 90)).toBe(0);
		expect(follow(1, -90)).toBe(1);
		expect(follow(1, 90)).toBeCloseTo(1.25);
		expect(follow(2, -90)).toBeCloseTo(1.75);
		expect(follow(STOPS - 1, 400)).toBe(STOPS - 1);
	});
});

test('each language says what TRADEMARKS.md says, no more and no less', async () => {
	const terms = source('TRADEMARKS.md').toString();
	const count = (from: string, to: string) => (terms.slice(terms.indexOf(from), terms.indexOf(to)).match(/^- /gm) ?? []).length;
	const [may, ask] = [count('You may, without asking', 'You may not'), count('You may not', 'RØDE and RØDECaster are trademarks')];
	expect([may, ask]).toEqual([3, 3]);
	for (const code of CODES) {
		const { rights, heading } = (await load(code)).messages.brand;
		expect([rights.may.items.length, rights.ask.items.length], code).toEqual([may, ask]);
		expect(rights.text, code).toContain('MPL 2.0');
		expect(rights.text, code).toContain('tokens.css');
		expect(heading.split('\n').length, code).toBe(2);
	}
});

const BUILD = 'build';
const BASE = process.env['SITE_BASE'] ?? '';
const built = existsSync(`${BUILD}/index.html`);
const pageOf = (code: string) => readFileSync(`${BUILD}/${code === DEFAULT ? '' : `${code}/`}brand/index.html`, 'utf8');

test.skipIf(!built)('the page of each language gives every file, shows drawings only, and the footer of every page leads to it', () => {
	for (const code of CODES) {
		const page = pageOf(code);
		const links = [...page.matchAll(/<a\b[^>]*\bhref="([^"]*)"/g)].map((match) => match[1] ?? '');
		for (const name of [...FILES, ARCHIVE]) {
			expect(links, `${code} ${name}`).toContain(`${BASE}/brand/${name}`);
			expect(existsSync(`${BUILD}/brand/${name}`), name).toBe(true);
		}
		expect([...page.matchAll(/<img\b[^>]*\bsrc="([^"]*)"/g)].map((match) => match[1] ?? '').filter((src) => !/^data:image\/svg|\.svg$/.test(src)), code).toEqual([]);
		for (const match of page.slice(page.indexOf('<main')).matchAll(/<img\b[^>]*>/g)) expect(match[0], code).toMatch(/\bwidth="\d+".*\bheight="\d+"/);
		const home = `${code === DEFAULT ? '' : `/${code}`}/brand/`;
		for (const other of ['', 'features/', 'docs/install/']) expect(readFileSync(`${BUILD}/${code === DEFAULT ? '' : `${code}/`}${other}index.html`, 'utf8'), `${code} ${other}`).toContain(`href="${BASE}${home}"`);
	}
});

test.skipIf(!built)('someone who looks for the logo or the licence in the help finds the page, at a part that exists', () => {
	for (const code of CODES) {
		const prefix = code === DEFAULT ? '' : `/${code}`;
		const found = (JSON.parse(readFileSync(`${BUILD}/${code === DEFAULT ? '' : `${code}/`}search.json`, 'utf8')) as { path?: string; id: string }[]).filter(({ path }) => path);
		expect(found.filter(({ path }) => path === `${prefix}/brand/`).length, code).toBe(6);
		expect(found.filter(({ path }) => path === `${prefix}/licence/`).length, code).toBe(3);
		for (const { path, id } of found) {
			expect([`${prefix}/brand/`, `${prefix}/licence/`]).toContain(path ?? '');
			const page = path === `${prefix}/brand/` ? pageOf(code) : readFileSync(`${BUILD}${path}index.html`, 'utf8');
			expect(page, `${code} ${path} #${id}`).toContain(`id="${id}"`);
		}
	}
});

test.skipIf(!built)('the files of the kit that are served are those the script makes', async () => {
	const made = await kit();
	for (const name of [ARCHIVE, ...Object.values(GUIDELINES), ...TOKENS]) expect(readFileSync(`${BUILD}/brand/${name}`).equals(Buffer.from(made.get(name) ?? [])), name).toBe(true);
});
