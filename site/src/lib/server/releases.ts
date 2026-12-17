import { readFileSync } from 'node:fs';
import { SOURCE } from '#lib/config.ts';

export interface Asset {
	name: string;
	url: string;
	size: number;
	sha256: string | null;
}

export interface Release {
	version: string;
	date: string;
	url: string;
	assets: Asset[];
}

/** `unknown` is a failed request: the page must not claim that nothing was released. */
export type ReleaseState = { status: 'none' | 'unknown' } | { status: 'released'; release: Release };

export interface ApiRelease {
	tag_name: string;
	published_at: string;
	html_url: string;
	assets: { name: string; browser_download_url: string; size: number; digest?: string | null }[];
}

/** The release as the site keeps it, from what the GitHub API says of it. */
export function fromApi(body: ApiRelease): ReleaseState {
	return {
		status: 'released',
		release: {
			version: body.tag_name.replace(/^v/, ''),
			date: body.published_at,
			url: body.html_url,
			assets: body.assets.map((a) => ({
				name: a.name,
				url: a.browser_download_url,
				size: a.size,
				sha256: a.digest?.startsWith('sha256:') ? a.digest.slice(7) : null
			}))
		}
	};
}

/**
 * A release read from a JSON file in the shape of the GitHub API, named by the variable OPENSTENTOR_PRETEND_RELEASE.
 * Only for tests and pictures: it is refused on GitHub's own machines, where the site goes public.
 */
export function pretended(path: string | undefined = process.env['OPENSTENTOR_PRETEND_RELEASE'], onGitHub = process.env['GITHUB_ACTIONS'] === 'true'): ReleaseState | null {
	if (!path) return null;
	if (onGitHub) throw new Error('OPENSTENTOR_PRETEND_RELEASE must never be set where the site is published');
	console.warn(`Pretending that the release of ${path} exists: this build is not for publication.`);
	return fromApi(JSON.parse(readFileSync(path, 'utf8')) as ApiRelease);
}

async function fetchLatest(): Promise<ReleaseState> {
	const fake = pretended();
	if (fake) return fake;
	if (!SOURCE.api) return { status: 'none' };
	const token = process.env['GITHUB_TOKEN'];
	try {
		const response = await fetch(SOURCE.api, {
			headers: { accept: 'application/vnd.github+json', ...(token ? { authorization: `Bearer ${token}` } : {}) },
			signal: AbortSignal.timeout(15_000)
		});
		if (response.status === 404) return { status: 'none' };
		if (!response.ok) throw new Error(`HTTP ${response.status}`);
		return fromApi((await response.json()) as ApiRelease);
	} catch (error) {
		console.warn(`The latest release could not be read: ${error instanceof Error ? error.message : error}`);
		return { status: 'unknown' };
	}
}

let cache: Promise<ReleaseState> | undefined;
export const latestRelease = () => (cache ??= fetchLatest());
