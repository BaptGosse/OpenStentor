/**
 * Starts the folder of a language: `bun campaign/lang.ts new de`.
 * The language must already have its line in `src/lib/lang/languages.ts`. The texts are those of English, to be translated, and every page is in `fallback` until it is done.
 */
import { copyFileSync, existsSync, mkdirSync, readdirSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { CODES, DEFAULT } from '../src/lib/lang/languages.ts';
import { PAGES } from '../src/lib/lang/types.ts';

const [command, code] = process.argv.slice(2);
const root = join(import.meta.dir, '../src/lib/lang');

if (command !== 'new' || !code) {
	console.error('Usage: bun campaign/lang.ts new <code>');
	process.exit(2);
}
if (!CODES.includes(code) || code === DEFAULT) {
	console.error(`"${code}" is not a language to translate: add its line to src/lib/lang/languages.ts first.`);
	process.exit(1);
}
const target = join(root, code);
if (existsSync(target)) {
	console.error(`${target} exists already.`);
	process.exit(1);
}
mkdirSync(target);
for (const file of readdirSync(join(root, DEFAULT))) {
	if (file === 'index.ts') continue;
	copyFileSync(join(root, DEFAULT, file), join(target, file));
}
const index = readdirSync(join(root, DEFAULT)).includes('index.ts') ? join(root, DEFAULT, 'index.ts') : '';
const source = (await Bun.file(index).text()).replace(/\}\);\s*$/, `}, [${PAGES.map((page) => `'${page}'`).join(', ')}]);\n`);
writeFileSync(join(target, 'index.ts'), source);
console.log(`${target} is ready: translate the files, then take each page out of the list of index.ts.`);
