import { browser } from '$app/env';
import { language } from '#lib/lang/languages.ts';
import type { LayoutLoad } from './$types';

export const prerender = true;
export const trailingSlash = 'always';

/** Letters of the scripts that Radio Canada does not hold: the page waits for them, so that the film never draws its names in another font. */
const SAMPLE = { latin: '', cyrillic: 'Яя', han: '汉字' } as const;

export const load: LayoutLoad = async ({ data }) => {
	const { script } = language(data.lang);
	if (browser && data.fonts && script !== 'latin') {
		const weights = [400, 500, 600, 700].map((weight) => document.fonts.load(`${weight} 20px 'Radio Canada Variable'`, SAMPLE[script]));
		await Promise.race([Promise.allSettled(weights), new Promise((done) => setTimeout(done, 2500))]);
	}
	return data;
};
