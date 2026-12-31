import { existsSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import { EXTRAS, MANIFEST, THEMES, TOUR, type ExtraId, type Manifest, type Shot, type TourId, type Variants } from '#lib/screens.ts';

const complete = (shot: Shot | undefined): shot is Shot => !!shot && shot.files.length > 0 && shot.files.every(({ file }) => existsSync(join('static', file)));

/** Keeps the variants whose files are all there. */
export function kept(variants: Variants | undefined): Variants | undefined {
	if (!variants) return undefined;
	const found = Object.fromEntries(THEMES.flatMap((theme) => (complete(variants[theme]) ? [[theme, variants[theme]]] : []))) as Variants;
	return Object.keys(found).length ? found : undefined;
}

/** The pictures of the tour that `bun scripts/screens.ts` made and that are all on disk. Without a manifest, there are none. */
export function tour(): Manifest {
	const file = join('static', MANIFEST);
	if (!existsSync(file)) return {};
	let all: Manifest;
	try {
		all = JSON.parse(readFileSync(file, 'utf8')) as Manifest;
	} catch {
		return {};
	}
	const found: Manifest = {};
	for (const page of TOUR) {
		const simple = kept(all[page]?.simple);
		const advanced = kept(all[page]?.advanced);
		const more: Partial<Record<ExtraId, Variants>> = {};
		for (const { id } of (EXTRAS as Partial<Record<TourId, readonly { id: ExtraId }[]>>)[page] ?? []) {
			const extra = kept(all[page]?.more?.[id]);
			if (extra) more[id] = extra;
		}
		if (simple) found[page] = { simple, ...(advanced ? { advanced } : {}), ...(Object.keys(more).length ? { more } : {}) };
	}
	return found;
}

export type { TourId };
