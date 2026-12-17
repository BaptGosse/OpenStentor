import { SITE_URL } from './config.ts';

/** The public address of a path of the site, whatever the path the preview is served under. */
export const address = (path: string): string => new URL(path, `${SITE_URL}/`).href;

const LINE = String.fromCharCode(0x2028);
const PARAGRAPH = String.fromCharCode(0x2029);

/** Escapes what could close the script element that holds structured data. */
export const jsonLd = (data: object): string => JSON.stringify(data).replaceAll('<', '\\u003c').replaceAll(LINE, '\\u2028').replaceAll(PARAGRAPH, '\\u2029');
