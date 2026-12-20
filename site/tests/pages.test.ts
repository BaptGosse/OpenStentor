import { existsSync, readFileSync } from 'node:fs';
import { expect, test } from 'bun:test';
import { join } from 'node:path';
import { SITE_URL, SOURCE_PUBLIC } from '../src/lib/config.ts';
import { ROOT } from '../src/lib/campaign/load.ts';
import { DOCS, RETIRED } from '../src/lib/docs.ts';
import { CODES, DEFAULT, LANGUAGES, codeOf } from '../src/lib/lang/languages.ts';

const BUILD = 'build';
const BASE = process.env['SITE_BASE'] ?? '';
const built = existsSync(`${BUILD}/index.html`);
const html = (file: string) => readFileSync(`${BUILD}/${file}`, 'utf8');
const files = built ? [...new Bun.Glob('**/*.html').scanSync(BUILD)].filter((file) => file !== '404.html') : [];
const pages = files.filter((file) => !html(file).startsWith('<script>location.href='));
const tagOf = (code: string) => LANGUAGES.find((entry) => entry.code === code)?.tag ?? '';
const pathOfFile = (file: string) => `/${file.replace(/index\.html$/, '')}`;
const fileOfPath = (path: string) => `${path.slice(BASE.length).replace(/^\//, '')}index.html`;
const langOfFile = (file: string) => codeOf(pathOfFile(file));

/** The same page in each language, as the page says in its `hreflang` links. */
function alternates(file: string): Record<string, string> {
	const found: Record<string, string> = {};
	for (const match of html(file).matchAll(/<link rel="alternate" hreflang="([^"]+)" href="([^"]+)"/g)) found[match[1] ?? ''] = (match[2] ?? '').replace(SITE_URL, '');
	return found;
}

test.skipIf(!built)('every page of English is in each of the nine languages, with its hreflang links and its own address', () => {
	const english = pages.filter((file) => langOfFile(file) === DEFAULT && !/^(?:docs\/(?:reference-values|contributing|translating))\//.test(file));
	expect(english.length).toBeGreaterThan(10);
	const names = english.map((file) => file.replace(/index\.html$/, ''));
	expect(names).toEqual(expect.arrayContaining(['', 'features/', 'tour/', 'downloads/', 'guides/', 'docs/', 'tests/', 'brand/', 'licence/', 'credits/', ...DOCS.map((id) => `docs/${id}/`)]));
	for (const file of english) {
		const found = alternates(file);
		for (const entry of LANGUAGES) {
			const path = found[entry.tag];
			expect(path, `${file} has no hreflang ${entry.tag}`).toBeDefined();
			expect(existsSync(`${BUILD}${(path ?? '').slice(BASE.length)}index.html`), `${path} does not exist`).toBe(true);
			expect(html(fileOfPath(path ?? '')), path).toContain(`<html lang="${entry.tag}"`);
		}
		expect(found['x-default']).toBe(found['en']);
	}
});

test.skipIf(!built)('the language menu of a page leads to the same page in the other language, and the footer list says the same', () => {
	const faults: string[] = [];
	for (const file of pages) {
		const found = alternates(file);
		if (!Object.keys(found).length) continue;
		const lists = [...html(file).matchAll(/<ul[^>]*>(?:(?!<\/ul>).)*?<a href="[^"]*" lang="[^"]*" hreflang="[^"]*"(?:(?!<\/ul>).)*<\/ul>/gs)].map((match) => match[0]);
		expect(lists.length, file).toBe(2);
		for (const list of lists) {
			const links = [...list.matchAll(/<a href="([^"]*)" lang="[^"]*" hreflang="([^"]*)"/g)];
			expect(links.length, file).toBe(CODES.length);
			for (const [, href = '', tag = ''] of links) if (href.replaceAll('&amp;', '&') !== found[tag]?.replace(/^/, '')) faults.push(`${file}: ${tag} leads to ${href}, not ${found[tag]}`);
		}
	}
	expect(faults.slice(0, 20)).toEqual([]);
});

test.skipIf(!built)('no internal link of a language leads to another language, except the menu and the list of languages', () => {
	const faults: string[] = [];
	for (const file of pages) {
		const own = langOfFile(file);
		for (const match of html(file).matchAll(/<a\b([^>]*)>/g)) {
			const attributes = match[1] ?? '';
			const href = /\bhref="([^"]*)"/.exec(attributes)?.[1]?.replaceAll('&amp;', '&');
			if (!href?.startsWith('/') || /\bhreflang=/.test(attributes)) continue;
			const path = href.slice(BASE.length).split(/[?#]/)[0] ?? '';
			if (/\.[a-z0-9]+$/i.test(path.slice(path.lastIndexOf('/') + 1))) continue;
			if (codeOf(path) !== own) faults.push(`${file}: ${href}`);
		}
	}
	expect(faults.slice(0, 20)).toEqual([]);
});

/** Names printed on the console and names of distributions, which no language changes. */
const PRINTED = /^(System, Chat, Game, Music, Virtual A, Virtual B|Fedora, Nobara, |AlmaLinux, Rocky Linux, RHEL)/;

/** The sentences of a page: what stands in its paragraphs, items and cells, without code. */
function sentences(file: string): string[] {
	const body = html(file).replace(/<pre\b.*?<\/pre>/gs, '').replace(/<code\b.*?<\/code>/gs, '');
	return [...body.matchAll(/<(p|li|td|dd|dt)\b[^>]*>(.*?)<\/\1>/gs)]
		.map((match) => (match[2] ?? '').replace(/<[^>]+>/g, '').replace(/&[a-z#0-9]+;/gi, ' ').replace(/[\u00a0\u202f\s]+/g, ' ').trim())
		.filter((text) => text.length >= 40 && text.split(' ').filter((word) => /^\p{L}{3,}[,.;:]?$/u.test(word)).length >= 5 && !PRINTED.test(text));
}

test.skipIf(!built)('no English sentence is left on a page of another language', () => {
	const faults: string[] = [];
	for (const file of pages.filter((name) => langOfFile(name) !== DEFAULT)) {
		const english = alternates(file)['en'];
		if (!english) continue;
		const model = new Set(sentences(fileOfPath(english)));
		for (const text of sentences(file)) if (model.has(text)) faults.push(`${file}: ${text.slice(0, 70)}`);
	}
	expect(faults.slice(0, 20)).toEqual([]);
});

test.skipIf(!built)('the help is in every language with the anchors of the English titles, and the titles of its pages are those of the file', () => {
	for (const id of DOCS) {
		const anchors = (file: string) => [...html(file).matchAll(/<h([2-4]) id="([^"]+)"/g)].map((match) => `${match[1]}${match[2]}`);
		const model = anchors(`docs/${id}/index.html`);
		expect(model.length).toBeGreaterThan(3);
		for (const code of CODES) expect(anchors(`${code === DEFAULT ? '' : `${code}/`}docs/${id}/index.html`), `${code} ${id}`).toEqual(model);
	}
	expect(html('docs/install/index.html')).toContain('id="freeze-protection"');
	expect(html('zh/docs/install/index.html')).toContain('id="freeze-protection"');
});

test.skipIf(!built)('the help of a language links to its own pages, and its code and commands keep the spaces they have', () => {
	for (const code of CODES.filter((entry) => entry !== DEFAULT)) {
		const page = html(`${code}/docs/install/index.html`);
		expect(page, code).toContain(`href="${BASE}/${code}/docs/platforms/"`);
	}
	expect(html('fr/docs/install/index.html')).toMatch(/<pre><code>[^<]*dnf[^<]*<\/code><\/pre>/);
	expect(html('fr/docs/install/index.html')).not.toMatch(/<pre><code>[^<]*[\u00a0\u202f]/);
});

test.skipIf(!built)('the features of each language are words of its language, filtered by the same codes', () => {
	const count = (file: string) => (html(file).match(/<tr\b/g) ?? []).length;
	const model = count('features/index.html');
	expect(model).toBeGreaterThan(150);
	for (const code of CODES) {
		const page = html(`${code === DEFAULT ? '' : `${code}/`}features/index.html`);
		expect(count(`${code === DEFAULT ? '' : `${code}/`}features/index.html`), code).toBe(model);
		if (code !== DEFAULT) for (const english of ['On the console only', 'In the official app only', 'From launch', 'from launch', 'Not in the official tools']) expect(page, `${code} ${english}`).not.toContain(english);
	}
	expect(html('fr/features/index.html')).toContain('Sur la console seulement');
	expect(html('ru/features/index.html')).toContain('Только на консоли');
});

test.skipIf(!built)('the old addresses of the pages that left the site lead to the file, or to the help while it is private', () => {
	expect(redirectsOf().sort()).toEqual(Object.keys(RETIRED).sort());
	for (const slug of Object.keys(RETIRED)) {
		const page = html(`docs/${slug}/index.html`);
		expect(page).toContain('http-equiv="refresh"');
		expect(page).toMatch(/content="0;url=(?:https:\/\/github\.com\/[^"]+|\/docs\/)"/);
	}
	expect(html('sitemap.xml')).not.toContain('reference-values');
});

function redirectsOf(): string[] {
	return files.filter((file) => html(file).startsWith('<script>location.href=')).map((file) => /^docs\/([^/]+)\//.exec(file)?.[1] ?? '');
}

test.skipIf(!built)('the sitemap lists the help in every language, each with its nine versions', () => {
	const sitemap = html('sitemap.xml');
	for (const code of CODES) {
		for (const path of ['docs/', ...DOCS.map((id) => `docs/${id}/`)]) {
			const loc = `${SITE_URL}/${code === DEFAULT ? '' : `${code}/`}${path}`;
			const block = new RegExp(`<url>\\s*<loc>${loc.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')}</loc>(.*?)</url>`, 's').exec(sitemap)?.[1] ?? '';
			expect(block, loc).not.toBe('');
			expect((block.match(/hreflang=/g) ?? []).length, loc).toBe(CODES.length + 1);
		}
	}
});

test.skipIf(!built)('the missing page speaks every language, shows the one of the address, and the head script chooses', () => {
	const page = readFileSync(`${BUILD}/404.html`, 'utf8');
	for (const entry of LANGUAGES) expect(page, entry.code).toContain(`data-code="${entry.code}"`);
	expect(page).toContain('data-missing="1"');
	expect(page).toContain('data-title="Page introuvable | OpenStentor"');
	expect(page).toContain('html[data-reader=');
	expect(page).toContain('Cette page n’existe pas');
});

test.skipIf(!built || !SOURCE_PUBLIC)('every link to a file of the repository leads to a file that is in it', () => {
	const faults: string[] = [];
	let found = 0;
	for (const file of [...pages, ...files.filter((name) => html(name).startsWith('<script>location.href='))]) {
		for (const match of html(file).matchAll(/href="https:\/\/github\.com\/BaptGosse\/OpenStentor\/blob\/main\/([^"#?]+)/g)) {
			found++;
			if (!existsSync(join(ROOT, decodeURIComponent(match[1] ?? '')))) faults.push(`${file}: ${match[1]}`);
		}
	}
	expect(found).toBeGreaterThan(5);
	expect(faults).toEqual([]);
});
