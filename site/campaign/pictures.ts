/**
 * Makes the pictures of the application that the pages show, from the screenshots in `screenshots/<language>/`.
 * The screenshots themselves stay out of the site. A new one is a `.png`, kept out of the repository; the one the repository
 * carries is a `.webp`. A page without its pictures is not published: in a production build, a missing one is an error.
 * `campaign/screens.ts` takes them all with a built application.
 */
import { existsSync, mkdirSync, statSync } from 'node:fs';
import { join } from 'node:path';
import { LANGUAGES } from '../src/lib/lang/languages.ts';
import { pictureFile, PICTURES, type Picture } from '../src/lib/screenshots.ts';

for (const { code } of LANGUAGES.filter((language) => language.code !== 'qps')) {
	mkdirSync(`static/screenshots/${code}`, { recursive: true });
	for (const [name, widths] of Object.entries(PICTURES) as [Picture, readonly number[]][]) {
		const source = ['png', 'webp'].map((kind) => `screenshots/${code}/${name}.${kind}`).find((file) => existsSync(file));
		if (!source) {
			const problem = `No screenshots/${code}/${name}.png nor .webp`;
			if (process.env['SITE_PRODUCTION'] === 'true') throw new Error(`${problem}: the pages would miss a picture of the application.`);
			console.warn(problem);
			continue;
		}
		for (const width of widths) {
			const file = join('static', pictureFile(name, width, code));
			if (existsSync(file) && statSync(file).mtimeMs > statSync(source).mtimeMs) continue;
			const bytes = await new Bun.Image(source).resize(width).webp({ quality: 84 }).bytes();
			await Bun.write(file, bytes);
			console.log(`${file.padEnd(48)}${Math.round(bytes.length / 1000)} kB`);
		}
	}
}
