import { CODES, language, PREFIXED } from '#lib/lang/languages.ts';
import { DOCS } from '#lib/docs.ts';
import { brandPath, creditsPath, docPath, docsPath, downloadsPath, featuresPath, guidePath, guidesPath, homePath, legalPath, licencePath, tourPath } from '#lib/lang/paths.ts';
import { GUIDES } from '#lib/guides/index.ts';
import { MODIFIED } from '#lib/legal/index.ts';
import { address } from '#lib/seo.ts';
import { alternates, messagesOf } from './messages.ts';
import { DEFAULT } from '#lib/lang/languages.ts';
import type { Messages, PageId } from '#lib/lang/types.ts';

export interface Entry {
	path: string;
	/** The same page in each language that has it. */
	alternates?: Record<string, string>;
	modified?: string;
}

const pairs = async (page: PageId, path: (code: string, messages: Messages) => string, modified?: string | ((code: string) => Promise<string>)): Promise<Entry[]> => {
	const found = await alternates(page, path);
	return Promise.all(
		Object.entries(found).map(async ([code, own]) => {
			const day = typeof modified === 'function' ? await modified(code) : modified;
			return { path: own, alternates: found, ...(day ? { modified: day } : {}) };
		})
	);
};

/** Every page worth finding, as paths of the site. The test page and the search indexes are left out. */
export async function entries(): Promise<Entry[]> {
	const guides = await Promise.all(GUIDES.map((id) => pairs('guides', (code, messages) => guidePath(code, messages.guides.library[id].slug), async (code) => (await messagesOf(code)).guides.library[id].modified)));
	return [
		...(await pairs('home', homePath)),
		...(await pairs('guides', guidesPath)),
		...guides.flat(),
		...(await pairs('features', featuresPath)),
		...(await pairs('tour', tourPath)),
		...(await pairs('downloads', downloadsPath)),
		...(await pairs('brand', brandPath)),
		...(await pairs('licence', licencePath)),
		...(await pairs('credits', creditsPath)),
		...(await pairs('legal', (code, messages) => legalPath(code, messages.legal?.slug ?? ''), MODIFIED)),
		...(await pairs('docs', docsPath)),
		...(await Promise.all(DOCS.map((slug) => pairs('docs', (code) => docPath(code, slug))))).flat()
	];
}

export async function sitemap(): Promise<string> {
	const lines = (await entries()).map(({ path, alternates: versions, modified }) => {
		const links =
			versions && Object.keys(versions).length > 1
				? CODES.filter((code) => versions[code])
						.map((code) => `    <xhtml:link rel="alternate" hreflang="${language(code).tag}" href="${address(versions[code] ?? '/')}"/>`)
						.concat(versions[DEFAULT] ? `    <xhtml:link rel="alternate" hreflang="x-default" href="${address(versions[DEFAULT])}"/>` : [])
						.join('\n')
				: '';
		return [`  <url>`, `    <loc>${address(path)}</loc>`, modified ? `    <lastmod>${modified}</lastmod>` : '', links, `  </url>`].filter(Boolean).join('\n');
	});
	return `<?xml version="1.0" encoding="UTF-8"?>\n<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9" xmlns:xhtml="http://www.w3.org/1999/xhtml">\n${lines.join('\n')}\n</urlset>\n`;
}

export function robots(): string {
	const search = ['', ...PREFIXED.map((code) => `/${code}`)].map((start) => `Disallow: ${start}/search.json`).join('\n');
	return `User-agent: *\nAllow: /\n${search}\n\nSitemap: ${address('/sitemap.xml')}\n`;
}
