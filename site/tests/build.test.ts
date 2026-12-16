import { existsSync, readFileSync } from 'node:fs';
import { expect, test } from 'bun:test';
import { SITE_URL, SOURCE_PUBLIC } from '../src/lib/config.ts';

const BUILD = 'build';
const BASE = process.env['SITE_BASE'] ?? '';
const built = existsSync(`${BUILD}/index.html`);
const pages = built ? [...new Bun.Glob('**/*.html').scanSync(BUILD)].filter((file) => file !== '404.html') : [];
const html = (file: string) => readFileSync(`${BUILD}/${file}`, 'utf8');

/** Where the file of an internal address is, or nothing when it has none. */
function exists(path: string): boolean {
	const local = path.slice(BASE.length);
	return local.endsWith('/') ? existsSync(`${BUILD}${local}index.html`) : existsSync(`${BUILD}${local}`);
}

function addresses(file: string): string[] {
	const found = [...html(file).matchAll(/<(?:a|link)\b[^>]*?\bhref="([^"]*)"/g)].map((match) => (match[1] ?? '').replaceAll('&amp;', '&'));
	return found.filter((href) => href.startsWith('/') || href.startsWith(SITE_URL));
}

test.skipIf(!built)('no internal link is redirected: every address of a page ends with its slash and leads to a page', () => {
	const faults: string[] = [];
	for (const file of pages) {
		for (const href of addresses(file)) {
			const path = href.replace(SITE_URL, '').split(/[?#]/)[0] ?? '';
			const isFile = /\.[a-z0-9]+$/i.test(path.slice(path.lastIndexOf('/') + 1));
			if (!isFile && !path.endsWith('/')) faults.push(`${file}: ${href} has no final slash`);
			else if (!exists(path)) faults.push(`${file}: ${href} leads nowhere`);
		}
	}
	expect(faults.slice(0, 20)).toEqual([]);
	expect(pages.length).toBeGreaterThan(20);
});

test.skipIf(!built)('the sitemap lists only pages that exist, each with its slash', () => {
	const locs = [...html('sitemap.xml').matchAll(/<loc>([^<]+)<\/loc>/g)].map((match) => match[1] ?? '');
	expect(locs.length).toBeGreaterThan(20);
	for (const loc of locs) {
		expect(loc.startsWith(SITE_URL)).toBe(true);
		expect(loc.endsWith('/')).toBe(true);
		expect(existsSync(`${BUILD}${loc.slice(SITE_URL.length)}index.html`)).toBe(true);
	}
});

test.skipIf(!built || SOURCE_PUBLIC)('while the source is private, nothing of the site leads to its repository', () => {
	const faults: string[] = [];
	for (const file of [...pages, 'sitemap.xml', 'robots.txt', 'search.json', 'licences.txt']) {
		const text = readFileSync(`${BUILD}/${file}`, 'utf8');
		for (const found of text.match(/github\.com\/BaptGosse[^\s"'<)\\]*|api\.github\.com\/repos\/[^\s"'<)\\]*|github:BaptGosse\/\S+|--repo BaptGosse\S*/g) ?? []) faults.push(`${file}: ${found}`);
	}
	expect(faults.slice(0, 20)).toEqual([]);
});

interface Data {
	'@type': string;
	[key: string]: unknown;
}

function structured(file: string): Data[] {
	return [...html(file).matchAll(/<script type="application\/ld\+json">(.*?)<\/script>/gs)].map((match) => JSON.parse(match[1] ?? '') as Data);
}

test.skipIf(!built)('structured data says only what the site says: a named person, dates, one WebSite, no FAQ, no rating', () => {
	const all = pages.flatMap((file) => structured(file).map((data) => ({ file, data })));
	const types = all.map(({ data }) => data['@type']);
	expect(types).not.toContain('FAQPage');
	expect(types).not.toContain('Organization');
	expect(all.filter(({ data }) => data['@type'] === 'WebSite').map(({ file }) => file)).toEqual(['index.html']);
	for (const { data } of all) {
		expect(JSON.stringify(data)).not.toMatch(/aggregateRating|"review"|ratingValue/);
		if (data['@type'] === 'TechArticle') {
			expect(data['author']).toEqual({ '@type': 'Person', name: 'Baptiste Gosselin' });
			expect(data['datePublished']).toMatch(/^\d{4}-\d{2}-\d{2}$/);
			expect(String(data['dateModified']) >= String(data['datePublished'])).toBe(true);
			expect(data).not.toHaveProperty('publisher');
		}
		if (data['@type'] === 'SoftwareApplication') expect(data['author']).toEqual({ '@type': 'Person', name: 'Baptiste Gosselin' });
	}
	expect(types.filter((type) => type === 'TechArticle').length).toBe(8);
});

test.skipIf(!built)('each guide has the date of its own last check in the sitemap, and the pages without a date have none', () => {
	const sitemap = html('sitemap.xml');
	for (const file of pages.filter((name) => /^(fr\/)?guides\/[^/]+\/index\.html$/.test(name))) {
		const date = /<time datetime="([^"]+)"/.exec(html(file))?.[1];
		const loc = `${SITE_URL}/${file.replace('index.html', '')}`;
		expect(sitemap).toContain(`<loc>${loc}</loc>\n    <lastmod>${date}</lastmod>`);
	}
	expect(sitemap).not.toMatch(/<loc>[^<]*\/(features|downloads|docs)\/<\/loc>\s*<lastmod>/);
});

test.skipIf(!built)('a French page says on the link when it leads to a page that exists in English only', () => {
	const faults: string[] = [];
	for (const file of pages.filter((name) => name.startsWith('fr/'))) {
		for (const match of html(file).matchAll(/<a\b[^>]*?href="([^"]*)"[^>]*>(.*?)<\/a>/gs)) {
			const [, href = '', inner = ''] = match;
			const path = href.slice(BASE.length).split('#')[0];
			if (!/^\/(features|tests|downloads|docs|licences\.txt)(\/|$)/.test(path ?? '')) continue;
			if (!/anglais|\(EN\)/.test(inner)) faults.push(`${file}: ${href} "${inner.replace(/<[^>]+>/g, '').slice(0, 40)}"`);
		}
	}
	expect(faults.slice(0, 20)).toEqual([]);
});

test.skipIf(!built)('the date of a check is written with the punctuation of its language', () => {
	for (const file of pages.filter((name) => /guides\/[^/]+\/index\.html$/.test(name))) {
		const line = /<p class="meta[^"]*">([^<]*)<time/.exec(html(file))?.[1] ?? '';
		if (file.startsWith('fr/')) expect(line).toMatch(/Dernière vérification[\u00a0\u202f]:\s*$/u);
		else expect(line).toMatch(/Last checked:\s*$/);
	}
});

test.skipIf(!built)('every indexable page has a title of 60 characters at most and a description that fits a result', () => {
	const faults: string[] = [];
	for (const file of pages) {
		const page = html(file);
		const title = (/<title>([^<]*)<\/title>/.exec(page)?.[1] ?? '').replaceAll('&amp;', '&');
		const description = (/<meta name="description" content="([^"]*)"/.exec(page)?.[1] ?? '').replaceAll('&amp;', '&').replaceAll('&quot;', '"');
		if (title.length === 0 || title.length > 60) faults.push(`${file}: title of ${title.length}`);
		if (description.length < 110 || description.length > 158 || description.endsWith('…')) faults.push(`${file}: description of ${description.length}`);
	}
	expect(faults).toEqual([]);
});

test.skipIf(!built)('the test log stays out of the results and out of the sitemap, the others stay in', () => {
	const sitemap = html('sitemap.xml');
	for (const file of ['tests/index.html']) {
		expect(html(file)).toContain('<meta name="robots" content="noindex,follow"');
		expect(sitemap).not.toContain(`${SITE_URL}/${file.replace('index.html', '')}</loc>`);
	}
	for (const file of pages.filter((name) => name !== 'tests/index.html')) expect(html(file)).not.toContain('name="robots"');
});
