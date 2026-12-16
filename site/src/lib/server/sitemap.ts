import { guide, GUIDES, guidePath, indexPath } from '#lib/guides/index.ts';
import { legalPath, MODIFIED } from '#lib/legal/index.ts';
import { address } from '#lib/seo.ts';
import { docs } from './docs.ts';

export interface Entry {
	path: string;
	/** The same page in each language, when there is one. */
	alternates?: { en: string; fr: string };
	modified?: string;
}

/** Every page worth finding, as paths of the site. The test log and the search index are left out. */
export function entries(): Entry[] {
	const pair = (en: string, fr: string): Entry[] => [
		{ path: en, alternates: { en, fr } },
		{ path: fr, alternates: { en, fr } }
	];
	return [
		...pair('/', '/fr/'),
		...pair(indexPath('en'), indexPath('fr')),
		...GUIDES.flatMap((id) => pair(guidePath('en', id), guidePath('fr', id)).map((entry, index) => ({ ...entry, modified: guide(index ? 'fr' : 'en', id).modified }))),
		{ path: '/features/' },
		{ path: '/downloads/' },
		{ path: '/docs/' },
		...pair(legalPath('en'), legalPath('fr')).map((entry) => ({ ...entry, modified: MODIFIED })),
		...docs().map(({ slug }) => ({ path: `/docs/${slug}/` }))
	];
}

export function sitemap(): string {
	const lines = entries().map(({ path, alternates, modified }) => {
		const links = alternates
			? (['en', 'fr'] as const)
					.map((code) => `    <xhtml:link rel="alternate" hreflang="${code}" href="${address(alternates[code])}"/>`)
					.concat(`    <xhtml:link rel="alternate" hreflang="x-default" href="${address(alternates.en)}"/>`)
					.join('\n')
			: '';
		return [`  <url>`, `    <loc>${address(path)}</loc>`, modified ? `    <lastmod>${modified}</lastmod>` : '', links, `  </url>`].filter(Boolean).join('\n');
	});
	return `<?xml version="1.0" encoding="UTF-8"?>\n<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9" xmlns:xhtml="http://www.w3.org/1999/xhtml">\n${lines.join('\n')}\n</urlset>\n`;
}

export function robots(): string {
	return `User-agent: *\nAllow: /\nDisallow: /search.json\n\nSitemap: ${address('/sitemap.xml')}\n`;
}
