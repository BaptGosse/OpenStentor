import { existsSync } from 'node:fs';
import { join } from 'node:path';
import { PICTURES, pictureFile, type Picture } from '#lib/screenshots.ts';

/** The pictures that `bun run pictures` could make in a language. Missing ones are left out. */
export const pictures = (lang: string): Picture[] =>
	(Object.keys(PICTURES) as Picture[]).filter((name) => PICTURES[name].every((width) => existsSync(join('static', pictureFile(name, width, lang)))));
