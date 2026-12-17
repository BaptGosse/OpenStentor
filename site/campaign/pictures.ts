/**
 * Makes the pictures of the application that the pages show, from the screenshots in `screenshots/`.
 * The screenshots themselves stay out of the site. A new one is a `.png`, kept out of the repository; the one the repository
 * carries is a `.webp`. A page without its pictures is not published: in a production build, a missing one is an error.
 */
import { existsSync, mkdirSync, statSync } from 'node:fs';
import { join } from 'node:path';
import { pictureFile, PICTURES, type Picture } from '../src/lib/screenshots.ts';

mkdirSync('static/screenshots', { recursive: true });
for (const [name, widths] of Object.entries(PICTURES) as [Picture, readonly number[]][]) {
	const source = ['png', 'webp'].map((kind) => `screenshots/${name}.${kind}`).find((file) => existsSync(file));
	if (!source) {
		if (process.env['SITE_PRODUCTION'] === 'true') throw new Error(`No screenshots/${name}.png nor .webp: the pages would miss a picture of the application.`);
		console.warn(`No screenshots/${name}.png nor .webp`);
		continue;
	}
	for (const width of widths) {
		const file = join('static', pictureFile(name, width));
		if (existsSync(file) && statSync(file).mtimeMs > statSync(source).mtimeMs) continue;
		const bytes = await new Bun.Image(source).resize(width).webp({ quality: 84 }).bytes();
		await Bun.write(file, bytes);
		console.log(`${file.padEnd(48)}${Math.round(bytes.length / 1000)} kB`);
	}
}
