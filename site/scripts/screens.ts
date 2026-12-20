/**
 * Makes the pictures of the tour from the ones the integration workflow takes of the application in demo mode.
 * Usage: bun scripts/screens.ts FOLDER   (the `pictures` folder of the `openstentor-linux` artifact)
 * Writes WebP files at two widths and `manifest.json` into `static/screens/`. A missing picture is skipped with a note:
 * the page of the tour shows nothing for it, and the build still passes.
 */
import { existsSync, mkdirSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { extraFile, fileOf, FOLDER, MANIFEST, SOURCE_WIDTH, sourceName, WIDTHS, wanted, wantedExtras, type Manifest, type Shot } from '../src/lib/screens.ts';
import { webpSize } from '../src/lib/server/webp.ts';

const given = process.argv[2];
if (!given) throw new Error('Usage: bun scripts/screens.ts FOLDER');
if (!existsSync(given)) throw new Error(`No such folder: ${given}`);

const manifest: Manifest = {};
const missing: string[] = [];
let made = 0;

async function convert(source: string, name: (width: number) => string): Promise<{ shot: Shot; made: number }> {
	const files: Shot['files'] = [];
	let size = { width: 0, height: 0 };
	let count = 0;
	for (const width of WIDTHS) {
		const file = name(width);
		const bytes = await new Bun.Image(source).resize(width).webp({ quality: 84 }).bytes();
		mkdirSync(dirname(join('static', file)), { recursive: true });
		await Bun.write(join('static', file), bytes);
		files.push({ width, file });
		if (width === Math.max(...WIDTHS)) size = webpSize(bytes) ?? { width, height: Math.round((width * 800) / SOURCE_WIDTH) };
		console.log(`${file.padEnd(44)}${Math.round(bytes.length / 1000)} kB`);
		count++;
	}
	return { shot: { ...size, files }, made: count };
}

for (const { theme, page, advanced } of wanted()) {
	const source = join(given, `${sourceName(theme, page, advanced)}.png`);
	if (!existsSync(source)) {
		missing.push(sourceName(theme, page, advanced));
		continue;
	}
	const done = await convert(source, (width) => fileOf(theme, page, advanced, width));
	made += done.made;
	const entry = (manifest[page] ??= {});
	const mode = advanced ? (entry.advanced ??= {}) : (entry.simple ??= {});
	mode[theme] = done.shot;
}

for (const { theme, page, id, source: name } of wantedExtras()) {
	const source = join(given, `${name}.png`);
	if (!existsSync(source)) {
		missing.push(name);
		continue;
	}
	const done = await convert(source, (width) => extraFile(theme, page, id, width));
	made += done.made;
	const more = ((manifest[page] ??= {}).more ??= {});
	(more[id] ??= {})[theme] = done.shot;
}

mkdirSync(join('static', FOLDER), { recursive: true });
await Bun.write(join('static', MANIFEST), `${JSON.stringify(manifest, null, '\t')}\n`);
console.log(`${made} files written, manifest in static/${MANIFEST}`);
if (missing.length) console.warn(`No picture for ${missing.length} of ${wanted().length + wantedExtras().length}, left out of the tour: ${missing.join(', ')}`);
