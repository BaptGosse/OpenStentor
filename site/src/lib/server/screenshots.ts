import { existsSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import { pngSize } from '#lib/campaign/png.ts';

export interface Screenshot {
	name: string;
	width: number;
	height: number;
}

/** Screenshots placed in `static/screenshots` by the Pages workflow. Missing ones are left out. */
export function screenshot(name: string): Screenshot | null {
	const path = join('static/screenshots', `${name}.png`);
	const size = existsSync(path) ? pngSize(readFileSync(path)) : null;
	return size && { name, ...size };
}
