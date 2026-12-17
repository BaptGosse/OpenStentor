/**
 * Makes the fonts of the languages that Radio Canada cannot write: `bun campaign/fonts.ts`.
 * For each such language, a single woff2 cut to the characters its texts use, and the stylesheet that declares it under the name of the site's own font:
 * where Radio Canada has a letter it keeps it, where it has none the file takes over (`unicode-range`).
 * Cyrillic comes from Onest, Chinese from Noto Sans SC; both are under the SIL Open Font License.
 */
import { createHash } from 'node:crypto';
import { existsSync, mkdirSync, readdirSync, readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import subsetFont from 'subset-font';
import { LANGUAGES, type Language } from '../src/lib/lang/languages.ts';

const root = join(import.meta.dir, '..');
const cache = join(root, '.cache/fonts');
const out = join(root, 'static/fonts');

const NOTO = {
	file: join(cache, 'NotoSansSC-wght.ttf'),
	url: 'https://raw.githubusercontent.com/google/fonts/a85815a42757630ce188fdad368c2dfc444d4773/ofl/notosanssc/NotoSansSC%5Bwght%5D.ttf',
	sha256: 'a3041811a78c361b1de50f953c805e0244951c21c5bd412f7232ef0d899af0da'
};

/** The weights the site draws, from the light of the film's letters to the bold of the titles. */
const WEIGHTS = { min: 300, max: 700 };

const files = (dir: string): string[] => readdirSync(dir, { withFileTypes: true }).flatMap((entry) => (entry.isDirectory() ? files(join(dir, entry.name)) : [join(dir, entry.name)]));

/** The characters a language writes that Radio Canada has not: those of its texts, from its own script. */
function characters({ code, script, name }: Language): number[] {
	const text = files(join(root, 'src/lib/lang', code)).map((file) => readFileSync(file, 'utf8')).join('') + name;
	const wanted = (point: number) =>
		script === 'cyrillic' ? point >= 0x400 && point <= 0x52f : point >= 0x2e80 || (point >= 0x2018 && point <= 0x201d) || point === 0x2014 || point === 0x2026 || point === 0xb7;
	return [...new Set([...text].map((char) => char.codePointAt(0) ?? 0).filter(wanted))].sort((a, b) => a - b);
}

/** Ranges for `unicode-range`: consecutive characters are joined. */
function ranges(points: number[]): string {
	const found: string[] = [];
	for (let i = 0; i < points.length; ) {
		let j = i;
		while (points[j + 1] === (points[j] ?? 0) + 1) j++;
		const [from, to] = [points[i] ?? 0, points[j] ?? 0];
		found.push(from === to ? `U+${from.toString(16).toUpperCase()}` : `U+${from.toString(16).toUpperCase()}-${to.toString(16).toUpperCase()}`);
		i = j + 1;
	}
	return found.join(',');
}

async function notoFile(): Promise<Buffer> {
	if (!existsSync(NOTO.file)) {
		mkdirSync(cache, { recursive: true });
		const answer = await fetch(NOTO.url);
		if (!answer.ok) throw new Error(`Noto Sans SC could not be fetched: ${answer.status}`);
		writeFileSync(NOTO.file, Buffer.from(await answer.arrayBuffer()));
	}
	const bytes = readFileSync(NOTO.file);
	if (createHash('sha256').update(bytes).digest('hex') !== NOTO.sha256) throw new Error('Noto Sans SC is not the file that was pinned.');
	return bytes;
}

const source = async (script: Language['script']): Promise<Buffer> =>
	script === 'cyrillic' ? readFileSync(join(root, 'node_modules/@fontsource-variable/onest/files/onest-cyrillic-wght-normal.woff2')) : notoFile();

mkdirSync(out, { recursive: true });
for (const language of LANGUAGES) {
	if (language.script === 'latin') continue;
	const points = characters(language);
	if (!points.length) continue;
	const font = await subsetFont(await source(language.script), String.fromCodePoint(...points), { targetFormat: 'woff2', variationAxes: { wght: WEIGHTS } });
	writeFileSync(join(out, `${language.code}.woff2`), font);
	writeFileSync(
		join(out, `${language.code}.css`),
		`@font-face{font-family:'Radio Canada Variable';font-style:normal;font-display:swap;font-weight:${WEIGHTS.min} ${WEIGHTS.max};src:url(${language.code}.woff2) format('woff2');unicode-range:${ranges(points)}}\n`
	);
	console.log(`${language.code}: ${points.length} characters, ${Math.round(font.length / 100) / 10} kB`);
}
