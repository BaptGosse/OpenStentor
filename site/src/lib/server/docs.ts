import { existsSync, readdirSync, readFileSync } from 'node:fs';
import { dirname, join, normalize, relative } from 'node:path';
import { link } from '#lib/link.ts';
import { ROOT } from '#lib/campaign/load.ts';
import { REPOSITORY, SOURCE } from '#lib/config.ts';
import { withoutRepository } from './hide.ts';
import { render, type Rendered } from './markdown.ts';

export interface DocPage extends Rendered {
	slug: string;
	title: string;
	file: string;
	group: 'Using it' | 'Protocol' | 'Project';
}

/** Order of the pages that have one; the others follow in alphabetical order. */
const ORDER = ['docs/install.md', 'docs/automation.md', 'docs/reference-values.md', 'docs/protocol/README.md', 'docs/protocol/values.md'];
/** Pages of the site itself, and notes that are only useful inside the repository. The README says what the home page says. */
const EXCLUDED = ['docs/design.md', 'docs/feature-parity.md', 'docs/repositories.md', 'docs/protocol/values.md', 'docs/protocol/hardware-checks.md'];

function files(): string[] {
	const found = ['CONTRIBUTING.md'];
	for (const dir of ['docs', 'docs/protocol']) {
		if (!existsSync(join(ROOT, dir))) continue;
		found.push(...readdirSync(join(ROOT, dir)).filter((n) => n.endsWith('.md')).map((n) => `${dir}/${n}`));
	}
	const rank = (file: string) => (ORDER.includes(file) ? ORDER.indexOf(file) : ORDER.length);
	return found.filter((f) => !EXCLUDED.includes(f)).sort((a, b) => rank(a) - rank(b) || a.localeCompare(b));
}

function slugOf(file: string): string {
	return file.replace(/^docs\//, '').replace(/\/README\.md$/, '').replace(/\.md$/, '').toLowerCase();
}

function linker(file: string, pages: string[]) {
	return (href: string) => {
		if (!SOURCE.open && href.includes(REPOSITORY)) return null;
		if (/^([a-z]+:|#)/i.test(href)) return href;
		const [path = '', hash] = href.split('#', 2);
		const target = relative('.', normalize(join(dirname(file), path)));
		const anchor = hash ? `#${hash}` : '';
		if (target === 'docs/feature-parity.md') return link('/features');
		if (target.startsWith('docs/tests')) return link('/tests');
		if (pages.includes(target)) return `${link('/docs/[...slug]', { slug: slugOf(target) })}${anchor}`;
		const url = SOURCE.file(target);
		return url && `${url}${anchor}`;
	};
}

let cache: DocPage[] | undefined;

export function docs(): DocPage[] {
	if (cache) return cache;
	const list = files();
	cache = list.map((file) => {
		const rendered = render(withoutRepository(readFileSync(join(ROOT, file), 'utf8'), SOURCE.open), linker(file, list));
		return {
			...rendered,
			slug: slugOf(file),
			title: rendered.headings.find((h) => h.depth === 1)?.text ?? slugOf(file),
			file,
			group: file.startsWith('docs/protocol/') ? 'Protocol' : file === 'CONTRIBUTING.md' ? 'Project' : 'Using it'
		};
	});
	return cache;
}
