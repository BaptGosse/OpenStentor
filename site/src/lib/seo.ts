import { SITE_URL } from './config.ts';

export type Language = 'en' | 'fr';

/** The public address of a path of the site, whatever the path the preview is served under. */
export const address = (path: string): string => new URL(path, `${SITE_URL}/`).href;

/** What a link to the site shows: the mark, the name and the motto, drawn at build time. */
export const SOCIAL_ALT: Record<Language, string> = {
	en: 'OpenStentor, the mark of fifty bars, and the motto: Loud, clear and free as the air.',
	fr: 'OpenStentor, la marque aux cinquante barres, et la devise : Haut, fort et libre comme l’air.'
};

/** Escapes what could close the script element that holds structured data. */
export const jsonLd = (data: object): string => JSON.stringify(data).replace(/</g, '\\u003c').replace(/\u2028/g, '\\u2028').replace(/\u2029/g, '\\u2029');
