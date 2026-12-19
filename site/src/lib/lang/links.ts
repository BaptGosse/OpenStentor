import { DEFAULT, type Code } from './languages.ts';
import { brandPath, creditsPath, downloadsPath, featuresPath, docPath, docsPath, guidesPath, homePath, licencePath, testsPath, tourPath } from './paths.ts';
import type { PageId } from './types.ts';

/**
 * The address a link of the texts leads to, without the base path: a page of the site, in the language of the reader when it is done in it.
 * A language whose page is not done yet leads to the English one: the tests refuse that for every language of the site.
 */
export function pathOf(name: string, lang: Code, offered: Record<PageId, boolean>): string {
	const own = (page: PageId, path: (code: Code) => string) => path(offered[page] ? lang : DEFAULT);
	if (name === 'home') return homePath(lang);
	if (name === 'features') return own('features', featuresPath);
	if (name === 'tour') return own('tour', tourPath);
	if (name === 'downloads') return own('downloads', downloadsPath);
	if (name === 'docs') return own('docs', docsPath);
	if (name === 'guides') return own('guides', guidesPath);
	if (name === 'tests') return own('tests', testsPath);
	if (name === 'brand') return own('brand', brandPath);
	if (name === 'licence') return own('licence', licencePath);
	if (name === 'credits' || name === 'licences') return own('credits', creditsPath);
	if (name.startsWith('docs:')) return own('docs', (code) => docPath(code, name.slice(5)));
	return homePath(lang);
}
