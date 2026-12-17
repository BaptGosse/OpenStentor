import { NAME } from './brand.ts';

/** Whether the source repository can be read by anyone. While it is not, the site links to nothing in it. */
export const SOURCE_PUBLIC = true;

/** The only place that names the repository and the address of the site. */
export const REPOSITORY = `BaptGosse/${NAME}`;
export const SITE_URL = 'https://openstentor.baptgosse.eu';
export const LICENCE_URL = 'https://www.mozilla.org/MPL/2.0/';

/** Every address inside the repository. Each is `null` while the repository is private, and no page may show a link then. */
export interface Source {
	open: boolean;
	url: string | null;
	releases: string | null;
	issues: string | null;
	/** The address that tells the latest release; read at build time. */
	api: string | null;
	file(path: string): string | null;
	commit(commit: string): string | null;
	issue(number: string): string | null;
}

export function source(open: boolean): Source {
	const url = open ? `https://github.com/${REPOSITORY}` : null;
	const under = (path: string) => (url ? `${url}/${path}` : null);
	return {
		open,
		url,
		releases: under('releases'),
		issues: under('issues'),
		api: open ? `https://api.github.com/repos/${REPOSITORY}/releases/latest` : null,
		file: (path) => under(`blob/main/${path}`),
		commit: (commit) => under(`commit/${commit}`),
		issue: (number) => under(`issues/${Number(number)}`)
	};
}

export const SOURCE = source(SOURCE_PUBLIC);

/**
 * The page of the application in the Microsoft Store. `null` until the listing exists: nothing of the Store shows on the site
 * before then, and the MSIX bundle is never offered to anyone while it cannot be installed (it is unsigned until a certificate exists).
 */
export const STORE_URL: string | null = null;

/** The address of the repository, which the notices written before the switch still link to; `scrub` in `legal/scrub.ts` cleans them. */
export const REPOSITORY_URL = `https://github.com/${REPOSITORY}`;
export const fileUrl = (path: string) => `${REPOSITORY_URL}/blob/main/${path}`;
