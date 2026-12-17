import { existsSync, readdirSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import { latestRelease } from '#lib/server/releases.ts';
import { pictures } from '#lib/server/screenshots.ts';
import { webpSize, type Size } from '#lib/server/webp.ts';

const STILLS = 'static/stills';

/** The pictures that `bun run stills` has drawn, with their size, so that the page does not move when they come. */
function stills(): Record<string, Size> {
	if (!existsSync(STILLS)) return {};
	const found = readdirSync(STILLS).filter((name) => name.endsWith('.webp'));
	return Object.fromEntries(found.flatMap((name) => {
		const size = webpSize(readFileSync(join(STILLS, name)));
		return size ? [[name.replace('.webp', ''), size]] : [];
	}));
}

export async function home(lang: string) {
	return { release: await latestRelease(), stills: stills(), views: pictures(lang) };
}
