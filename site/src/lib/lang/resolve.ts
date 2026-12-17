import { resolve } from '$app/paths';
import type { Path } from '$app/types';
import { slashed } from '#lib/paths.ts';

/** A path of the site, with the base path of a preview in front of it and its final slash. */
export const href = (path: string): string => slashed(resolve(path.replace(/^\//, '') as Path));

/** The base path of a preview, empty on the site's own domain. */
export const basePath = (): string => href('/').replace(/\/$/, '');
