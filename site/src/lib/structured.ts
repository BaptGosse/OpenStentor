import { NAME } from './brand.ts';
import { author, sameAs } from './author.ts';
import { LICENCE_URL, SOURCE, type Source } from './config.ts';
import { address } from './seo.ts';
import { CODES, language } from './lang/languages.ts';
import { generated } from './generated.ts';

interface Released {
	version: string;
	url: string;
}

/** The application, as the home page of each language describes it. */
export function application(lang: string, description: string, home: string, release?: Released, source: Source = SOURCE): object {
	return {
		'@context': 'https://schema.org',
		'@type': 'SoftwareApplication',
		name: NAME,
		url: address(home),
		description,
		inLanguage: language(lang).tag,
		applicationCategory: 'MultimediaApplication',
		operatingSystem: 'Linux',
		isAccessibleForFree: true,
		offers: { '@type': 'Offer', price: '0', priceCurrency: 'EUR' },
		license: LICENCE_URL,
		author: author(),
		...sameAs(source),
		image: address(generated(`stills/social-${lang}.jpg`)),
		...(release ? { softwareVersion: release.version, downloadUrl: release.url } : {})
	};
}

/** The one description of the site as a whole, given on the home page of the default language, which is the canonical home of the host. */
export function website(): object {
	return { '@context': 'https://schema.org', '@type': 'WebSite', name: NAME, url: address('/'), inLanguage: CODES.map((code) => language(code).tag) };
}

export interface Crumb {
	name: string;
	path: string;
}

export function breadcrumbs(trail: Crumb[]): object {
	return {
		'@context': 'https://schema.org',
		'@type': 'BreadcrumbList',
		itemListElement: trail.map(({ name, path }, index) => ({ '@type': 'ListItem', position: index + 1, name, item: address(path) }))
	};
}

export function article(lang: string, headline: string, description: string, path: string, published: string, modified: string): object {
	return {
		'@context': 'https://schema.org',
		'@type': 'TechArticle',
		headline,
		description,
		inLanguage: language(lang).tag,
		url: address(path),
		mainEntityOfPage: address(path),
		datePublished: published,
		dateModified: modified,
		author: author(),
		image: address(generated(`stills/social-${lang}.jpg`))
	};
}
