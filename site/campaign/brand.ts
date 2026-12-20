/**
 * Makes the files of the brand page in `static/brand`: the drawings of `assets/logo`, their pictures, the guidelines, and one
 * archive with all of it. `bun campaign/brand.ts`; the build starts it. The same sources always give the same bytes.
 */
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { initWasm, Resvg } from '@resvg/resvg-wasm';
import { ARCHIVE, DRAWINGS, FILES, FOLDER, GUIDELINES, pngName, svgName, TOKENS, type Drawing } from '../src/lib/identity/kit.ts';
import { zip } from './zip.ts';

const ROOT = join(import.meta.dir, '../..');
const read = (path: string) => readFileSync(join(ROOT, path));

let ready: Promise<void> | undefined;

/** Every file, by the name it is served under. */
export async function kit(): Promise<Map<string, Uint8Array>> {
	await (ready ??= initWasm(readFileSync(Bun.resolveSync('@resvg/resvg-wasm/index_bg.wasm', import.meta.dir))));
	const made = new Map<string, Uint8Array>();
	for (const [drawing, widths] of Object.entries(DRAWINGS) as [Drawing, readonly number[]][]) {
		const svg = read(`assets/logo/${svgName(drawing)}`);
		made.set(svgName(drawing), svg);
		for (const value of widths) made.set(pngName(drawing, value), new Resvg(svg, { fitTo: { mode: 'width', value } }).render().asPng());
	}
	for (const name of Object.values(GUIDELINES)) made.set(name, read(`docs/brand/${name}`));
	for (const name of TOKENS) made.set(name, read(`assets/logo/${name}`));

	const folder = ARCHIVE.replace('.zip', '');
	const place = (name: string) => `${folder}/${name.endsWith('.svg') ? 'svg/' : name.endsWith('.png') ? 'png/' : ''}${name}`;
	const inside = [['README.md', read('assets/logo/README.md')], ['TRADEMARKS.md', read('TRADEMARKS.md')], ...FILES.map((name) => [name, made.get(name)])] as [string, Uint8Array][];
	made.set(ARCHIVE, zip(inside.map(([name, bytes]) => [place(name), bytes])));
	return made;
}

if (import.meta.main) {
	const out = join(import.meta.dir, '../static', FOLDER);
	mkdirSync(out, { recursive: true });
	for (const [name, bytes] of await kit()) {
		writeFileSync(join(out, name), bytes);
		console.log(`${name.padEnd(52)}${Math.round(bytes.length / 1000)} kB`);
	}
}
