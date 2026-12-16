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

interface ApiRelease {
	tag_name: string;
	published_at: string;
	html_url: string;
	assets: { name: string; browser_download_url: string; size: number; digest?: string | null }[];
}

async function fetchLatest(): Promise<ReleaseState> {
	if (!SOURCE.api) return { status: 'none' };
	const token = process.env['GITHUB_TOKEN'];
	try {
		const response = await fetch(SOURCE.api, {
			headers: { accept: 'application/vnd.github+json', ...(token ? { authorization: `Bearer ${token}` } : {}) },
			signal: AbortSignal.timeout(15_000)
		});
		if (response.status === 404) return { status: 'none' };
		if (!response.ok) throw new Error(`HTTP ${response.status}`);
		const body = (await response.json()) as ApiRelease;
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
	} catch (error) {
		console.warn(`The latest release could not be read: ${error instanceof Error ? error.message : error}`);
		return { status: 'unknown' };
	}
}

let cache: Promise<ReleaseState> | undefined;
export const latestRelease = () => (cache ??= fetchLatest());
