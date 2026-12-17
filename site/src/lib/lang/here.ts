import { page } from '$app/state';
import { basePath, href } from './resolve.ts';

/**
 * The address of the page in its own language, without the base path. The bar may show the neutral address instead, and a click on an
 * anchor of the page makes the router read that one: canonical address, current link and the rest hold to this one.
 */
export const ownPath = (): string => page.data.alternates?.[page.data.lang] ?? (page.url.pathname.slice(basePath().length) || '/');

/** The same, with the base path, as the links of the page are written. */
export const ownHref = (): string => href(ownPath());
