import { existsSync, readFileSync } from 'node:fs';
import { dirname, join, normalize, relative, resolve } from 'node:path';
import { href as place } from '#lib/lang/resolve.ts';
import { ROOT } from '#lib/campaign/load.ts';
import { REPOSITORY, SOURCE, type Source } from '#lib/config.ts';
import { DOCS, type DocId } from '#lib/docs.ts';
import { DEFAULT, language, type Code } from '#lib/lang/languages.ts';
import { docPath, featuresPath, testsPath } from '#lib/lang/paths.ts';
import { withoutRepository } from './hide.ts';
import { messagesOf } from './messages.ts';
import { render, type Rendered, type Target } from './markdown.ts';

export interface DocPage extends Rendered {
	slug: DocId;
	title: string;
	/** The file of the repository the page is made from, in English. */
	file: string;
}

const fileOf = (id: DocId) => `docs/${id}.md`;

/** The Markdown of a page in a language: the file of `docs/` for English, the one of the folder of the language for the others. */
export function sourceOf(code: Code, id: DocId): string {
	const file = code === DEFAULT ? join(ROOT, fileOf(id)) : resolve('src/lib/lang', code, 'docs', `${id}.md`);
	if (!existsSync(file)) throw new Error(`${file} is missing: the help is written in every language.`);
	return readFileSync(file, 'utf8');
}

/**
 * Where a link of a page leads. The pages of the help and of the list of features stay in the language of the reader;
 * a file of the repository is in English, and the link says so. `note` is how the language says it.
 */
export function linker(file: string, code: Code, note: string, source: Source = SOURCE) {
	return (href: string): Target => {
		if (!source.open && href.includes(REPOSITORY)) return null;
		if (/^([a-z]+:|#)/i.test(href)) return href;
		const [path = '', hash] = href.split('#', 2);
		const target = relative('.', normalize(join(dirname(file), path)));
		const anchor = hash ? `#${hash}` : '';
		if (target === 'docs/feature-parity.md') return `${place(featuresPath(code))}${anchor}`;
		if (target.startsWith('docs/tests')) return place(testsPath(code));
		const page = DOCS.find((id) => fileOf(id) === target);
		if (page) return `${place(docPath(code, page))}${anchor}`;
		const url = source.file(target);
		if (!url) return null;
		return code === DEFAULT ? `${url}${anchor}` : { href: `${url}${anchor}`, note };
	};
}

const cache = new Map<Code, DocPage[]>();

/** The pages of the help in a language, rendered. Their titles carry the anchors of the English pages, by place. */
export function docs(code: Code, note = '', table = 'Table'): DocPage[] {
	const found = cache.get(code);
	if (found) return found;
	const typeset = language(code).typo;
	const made = DOCS.map((id): DocPage => {
		const file = fileOf(id);
		const read = (from: Code) => withoutRepository(sourceOf(from, id), SOURCE.open);
		const rendered =
			code === DEFAULT
				? render(read(code), linker(file, code, note), { typeset, table })
				: render(read(code), linker(file, code, note), { typeset, table, ids: render(read(DEFAULT), linker(file, DEFAULT, '')).headings.map((heading) => heading.id) });
		return { ...rendered, slug: id, title: rendered.headings.find((heading) => heading.depth === 1)?.text ?? id, file };
	});
	cache.set(code, made);
	return made;
}

/** The pages of the help in a language, with the words of the language for what the pages say of themselves. */
export async function pagesOf(code: Code): Promise<DocPage[]> {
	const { chrome, docs: copy } = await messagesOf(code);
	return docs(code, chrome.english, copy.table);
}
