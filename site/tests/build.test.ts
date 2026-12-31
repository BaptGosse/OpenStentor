import { existsSync, readFileSync } from 'node:fs';
import { expect, test } from 'bun:test';
import { SITE_URL, SOURCE_PUBLIC } from '../src/lib/config.ts';
import { CODES, DEFAULT, language } from '../src/lib/lang/languages.ts';
import { addressIn, named } from '../src/lib/lang/neutral.ts';
import { DOCS, RETIRED } from '../src/lib/docs.ts';
import { prefix } from '../src/lib/lang/languages.ts';
import { SCENES } from '../src/lib/studio/scenes.ts';

const BUILD = 'build';
const BASE = process.env['SITE_BASE'] ?? '';
const built = existsSync(`${BUILD}/index.html`);
const html = (file: string) => readFileSync(`${BUILD}/${file}`, 'utf8');
const files = built ? [...new Bun.Glob('**/*.html').scanSync(BUILD)].filter((file) => file !== '404.html') : [];
/** The files that only send the reader to another address: the old addresses of pages that left the site. */
const isRedirect = (file: string) => html(file).startsWith('<script>location.href=');
const redirects = files.filter(isRedirect);
const pages = files.filter((file) => !isRedirect(file));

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
	expect(types.filter((type) => type === 'TechArticle').length).toBe(pages.filter((name) => /(^|\/)guides\/[^/]+\/index\.html$/.test(name)).length);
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

test.skipIf(!built)('the date of a check is written with the punctuation of its language', () => {
	for (const file of pages.filter((name) => /^(fr\/)?guides\/[^/]+\/index\.html$/.test(name))) {
		const line = /<p class="meta[^"]*"><time[^>]*>([^<]*)<\/time>/.exec(html(file))?.[1] ?? '';
		if (file.startsWith('fr/')) expect(line).toMatch(/^Dernière vérification[\u00a0\u202f]: \d/u);
		else expect(line).toMatch(/^Last checked: \d/);
	}
});

test.skipIf(!built)('every English and French page has a title of 60 characters at most and a description that fits a result', () => {
	const faults: string[] = [];
	for (const file of pages.filter((name) => !/^(de|es|it|nl|da|ru|zh)\//.test(name))) {
		const page = html(file);
		const title = (/<title>([^<]*)<\/title>/.exec(page)?.[1] ?? '').replaceAll('&amp;', '&');
		const description = (/<meta name="description" content="([^"]*)"/.exec(page)?.[1] ?? '').replaceAll('&amp;', '&').replaceAll('&quot;', '"');
		if (title.length === 0 || title.length > 60) faults.push(`${file}: title of ${title.length}`);
		if (description.length < 110 || description.length > 158 || description.endsWith('…')) faults.push(`${file}: description of ${description.length}`);
	}
	expect(faults).toEqual([]);
});

const isTests = (file: string) => /^(?:[a-z]{2}\/)?tests\/index\.html$/.test(file);

test.skipIf(!built)('the tests page of every language stays out of the results and out of the sitemap, the others stay in', () => {
	const sitemap = html('sitemap.xml');
	const found = pages.filter(isTests);
	expect(found.length).toBe(CODES.length);
	for (const file of found) {
		expect(html(file)).toContain('<meta name="robots" content="noindex,follow"');
		expect(sitemap).not.toContain(`${SITE_URL}/${file.replace('index.html', '')}</loc>`);
	}
	for (const file of pages.filter((name) => !isTests(name))) expect(html(file)).not.toContain('name="robots"');
});

const HEAD_SCRIPT = readFileSync('src/lib/lang/inline.txt', 'utf8');

test.skipIf(!built)('every page puts its theme on before it is painted: the script runs in the head, before any style sheet, and the policy lets it', () => {
	const hash = `'sha256-${new Bun.CryptoHasher('sha256').update(HEAD_SCRIPT).digest('base64')}'`;
	const faults: string[] = [];
	for (const file of [...pages, '404.html']) {
		const page = html(file);
		const at = page.indexOf(HEAD_SCRIPT);
		const order = [page.indexOf('<meta name="color-scheme"'), page.lastIndexOf('<meta name="theme-color"'), at, page.indexOf('rel="stylesheet"'), page.indexOf('<body')];
		if (at < 0) faults.push(`${file}: no script`);
		else if (order.some((place, i) => place < 0 || place < (order[i - 1] ?? 0))) faults.push(`${file}: ${order.join()}`);
		if (page.indexOf(HEAD_SCRIPT, at + 1) > 0) faults.push(`${file}: two scripts`);
		if (!page.includes(hash)) faults.push(`${file}: the policy refuses the script`);
		if (/<script(?![^>]*\btype="application\/ld\+json")[^>]*\bsrc="[^"]*"(?![^>]*\b(?:async|defer|type="module")\b)/.test(page.slice(0, page.indexOf('</head>')))) faults.push(`${file}: a file holds the page back`);
		if (/<html[^>]*data-theme/.test(page)) faults.push(`${file}: a theme is written in the page`);
	}
	expect(faults).toEqual([]);
});

test.skipIf(!built)('each picture of the home page has its dark version, loaded alone: the condition comes first and no picture is asked for before it is known', () => {
	const homes = pages.filter((file) => /^(?:[a-z]{2}\/)?index\.html$/.test(file));
	expect(homes.length).toBeGreaterThan(1);
	for (const file of homes) {
		const pictures = [...html(file).matchAll(/<picture[^>]*>(.*?)<\/picture>/gs)].map((match) => match[1] ?? '');
		/* Every scene but the one that shows the application. */
		expect(pictures.length).toBe(SCENES.length - 1);
		for (const picture of pictures) {
			const parts = [...picture.matchAll(/<(source|img)\b[^>]*>/g)].map((match) => match[0]);
			const name = /stills\/(\w+)\.webp/.exec(parts.at(-1) ?? '')?.[1] ?? '';
			const named = parts.map((part) => /stills\/([\w-]+)\.webp/.exec(part)?.[1]);
			expect(named).toEqual(name === 'opening' ? ['opening-dark', 'opening'] : [`${name}-narrow-dark`, `${name}-dark`, `${name}-narrow`, name]);
			for (const part of parts) {
				const dark = /-dark\.webp/.test(part);
				expect(part.includes('data-night=')).toBe(dark);
				expect(part.includes('(prefers-color-scheme: dark)')).toBe(dark);
				expect(existsSync(`${BUILD}/stills/${/stills\/([\w-]+\.webp)/.exec(part)?.[1]}`)).toBe(true);
			}
			expect(parts.at(-1)).toContain('loading="lazy"');
		}
		expect(html(file)).not.toMatch(/<link[^>]*rel="preload"[^>]*stills\//);
		expect(html(file)).toContain(`data-opening="${BASE}/stills/opening.webp"`);
	}
});

test.skipIf(!built)('the dark pictures weigh no more than the light ones', () => {
	const weight = (names: string[]) => names.reduce((sum, name) => sum + readFileSync(`${BUILD}/stills/${name}.webp`).length, 0);
	const light = [...new Bun.Glob('*.webp').scanSync(`${BUILD}/stills`)].map((name) => name.replace('.webp', '')).filter((name) => !name.endsWith('-dark'));
	expect(light.length).toBeGreaterThan(15);
	for (const set of [['opening', 'ring'], ['opening', 'ring-bare'], light]) expect(weight(set.map((name) => `${name}-dark`))).toBeLessThanOrEqual(weight(set));
});

test.skipIf(!built)('every neutral page tells the head script where each language has it, and no other page tells anything', () => {
	const faults: string[] = [];
	for (const file of pages) {
		const page = html(file);
		const told = /<script data-base="[^"]*"(?: data-offered="([^"]*)")?/.exec(page)?.[1];
		const neutral = !/^[a-z]{2}\//.test(file) || !CODES.includes(file.slice(0, 2));
		const alternates = Object.fromEntries(
			[...page.slice(0, page.indexOf('</head>')).matchAll(/<link rel="alternate" hreflang="([^"]+)" href="([^"]+)"/g)].map((match) => [match[1] ?? '', (match[2] ?? '').replace(SITE_URL, '').slice(BASE.length)])
		);
		if (!neutral) {
			if (told) faults.push(`${file}: a page of a language tells the script something`);
			continue;
		}
		const others = Object.entries(alternates).filter(([tag]) => tag !== 'x-default' && tag !== 'en');
		if (others.length === 0) continue;
		if (!told) {
			faults.push(`${file}: tells nothing`);
			continue;
		}
		const here = (file === 'index.html' ? '' : file.replace('index.html', '')) as string;
		const codes = named(told);
		if (codes.length !== others.length) faults.push(`${file}: ${codes.join()} against ${others.map(([tag]) => tag).join()}`);
		for (const [tag, path] of others) {
			const code = CODES.find((candidate) => language(candidate).tag === tag) ?? tag;
			if (addressIn(told, code, here) !== path) faults.push(`${file}: ${code} leads to ${addressIn(told, code, here)}, not ${path}`);
		}
	}
	expect(faults.slice(0, 20)).toEqual([]);
});
