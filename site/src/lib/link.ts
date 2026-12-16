import { resolve } from '$app/paths';
import type { PathnameWithSearchOrHash, RouteIdWithSearchOrHash } from '$app/types';
import { slashed } from './paths.ts';

/** The only way to write an address of the site: the base path and the final slash are never forgotten. */
export function link<T extends RouteIdWithSearchOrHash | PathnameWithSearchOrHash>(...args: Parameters<typeof resolve<T>>): string {
	return slashed(resolve<T>(...args));
}
