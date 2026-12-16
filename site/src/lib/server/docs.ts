import { existsSync, readdirSync, readFileSync } from 'node:fs';
import { dirname, join, normalize, relative } from 'node:path';
import { resolve } from '$app/paths';
import { ROOT } from '#lib/campaign/load.ts';
import { fileUrl } from '#lib/config.ts';
import { render, type Rendered } from './markdown.ts';

export interface DocPage extends Rendered {
	slug: string;
	title: string;
	file: string;
	group: 'Using OpenCaster' | 'Protocol' | 'Project';
}

/** Order of the pages that have one; the others follow in alphabetical order. */
const ORDER = ['README.md', 'docs/install.md', 'docs/automation.md', 'docs/reference-values.md', 'docs/protocol/README.md', 'docs/protocol/values.md'];
/** Pages of the site itself, and notes that are only useful inside the repository. */
const EXCLUDED = ['docs/design.md', 'docs/feature-parity.md', 'docs/protocol/values.md', 'docs/protocol/hardware-checks.md'];
const TITLES: Record<string, string> = { 'README.md': 'Overview' };

function files(): string[] {
	const found = ['README.md', 'CONTRIBUTING.md'];
	for (const dir of ['docs', 'docs/protocol']) {
		if (!existsSync(join(ROOT, dir))) continue;
		found.push(...readdirSync(join(ROOT, dir)).filter((n) => n.endsWith('.md')).map((n) => `${dir}/${n}`));
	}
	const rank = (file: string) => (ORDER.includes(file) ? ORDER.indexOf(file) : ORDER.length);
	return found.filter((f) => !EXCLUDED.includes(f)).sort((a, b) => rank(a) - rank(b) || a.localeCompare(b));
}

function slugOf(file: string): string {
	if (file === 'README.md') return 'overview';
	return file.replace(/^docs\//, '').replace(/\/README\.md$/, '').replace(/\.md$/, '').toLowerCase();
}

function linker(file: string, pages: string[]) {
	return (href: string) => {
		if (/^([a-z]+:|#)/i.test(href)) return href;
		const [path = '', hash] = href.split('#', 2);
		const target = relative('.', normalize(join(dirname(file), path)));
		const anchor = hash ? `#${hash}` : '';
		if (target === 'docs/feature-parity.md') return resolve('/features');
		if (target.startsWith('docs/tests')) return resolve('/tests');
		if (pages.includes(target)) return `${resolve('/docs/[...slug]', { slug: slugOf(target) })}${anchor}`;
		return `${fileUrl(target)}${anchor}`;
	};
}

let cache: DocPage[] | undefined;

export function docs(): DocPage[] {
	if (cache) return cache;
	const list = files();
	cache = list.map((file) => {
		const rendered = render(readFileSync(join(ROOT, file), 'utf8'), linker(file, list));
		return {
			...rendered,
			slug: slugOf(file),
			title: TITLES[file] ?? rendered.headings.find((h) => h.depth === 1)?.text ?? slugOf(file),
			file,
			group: file.startsWith('docs/protocol/') ? 'Protocol' : file === 'CONTRIBUTING.md' ? 'Project' : 'Using OpenCaster'
		};
	});
	return cache;
}
