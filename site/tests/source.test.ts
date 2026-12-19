import { expect, test } from 'bun:test';
import { contactProblem } from '../src/lib/contact.ts';
import { source, type Source } from '../src/lib/config.ts';
import { fromSource } from '../src/lib/install.ts';
import { LEGAL as EN } from '../src/lib/lang/en/legal.ts';
import { LEGAL as FR } from '../src/lib/lang/fr/legal.ts';
import { scrub } from '../src/lib/legal/scrub.ts';
import type { Publisher } from '../src/lib/legal/publisher.ts';
import { withoutRepository } from '../src/lib/server/hide.ts';
import { sameAs } from '../src/lib/author.ts';

const PRIVATE = source(false);
const PUBLIC = source(true);
const NAMED: Publisher = { form: 'named', name: 'Ada Example' };
const WITH_MAIL: Publisher = { ...NAMED, email: 'project@example.org' };
const notice = (lang: 'en' | 'fr', publisher: Publisher, held: boolean, open: Source) => (lang === 'en' ? EN : FR).write(publisher, held, open);
const texts = (lang: 'en' | 'fr', publisher: Publisher, open: boolean) => JSON.stringify(notice(lang, publisher, false, source(open)));

test('a private repository has no address at all', () => {
	for (const value of [PRIVATE.url, PRIVATE.releases, PRIVATE.issues, PRIVATE.api, PRIVATE.file('LICENSE'), PRIVATE.commit('abc'), PRIVATE.issue('7')]) expect(value).toBeNull();
	expect(PRIVATE.open).toBe(false);
});

test('a public repository gives every address back', () => {
	expect(PUBLIC.url).toBe('https://github.com/BaptGosse/OpenStentor');
	expect(PUBLIC.releases).toBe('https://github.com/BaptGosse/OpenStentor/releases');
	expect(PUBLIC.issues).toBe('https://github.com/BaptGosse/OpenStentor/issues');
	expect(PUBLIC.api).toBe('https://api.github.com/repos/BaptGosse/OpenStentor/releases/latest');
	expect(PUBLIC.file('LICENSE')).toBe('https://github.com/BaptGosse/OpenStentor/blob/main/LICENSE');
	expect(PUBLIC.commit('abc')).toBe('https://github.com/BaptGosse/OpenStentor/commit/abc');
	expect(PUBLIC.issue('07')).toBe('https://github.com/BaptGosse/OpenStentor/issues/7');
});

test('the structured data and the build command name the repository only when it is public', () => {
	expect(sameAs(PRIVATE)).toEqual({});
	expect(sameAs(PUBLIC)).toEqual({ sameAs: ['https://github.com/BaptGosse/OpenStentor'] });
	expect(fromSource('fedora', PRIVATE)).toBeNull();
	expect(fromSource('fedora', PUBLIC, 'windows')).toMatch(/^cargo install --locked --git \S+ openstentor$/);
	expect(fromSource('fedora', PUBLIC)).toContain('cargo install --locked --git https://github.com/BaptGosse/OpenStentor openstentor');
});

test('the legal notice links to the repository only when it is public, in both languages', () => {
	for (const lang of ['en', 'fr'] as const) {
		for (const publisher of [NAMED, WITH_MAIL]) {
			expect(texts(lang, publisher, false)).not.toContain('github.com/BaptGosse');
			expect(texts(lang, publisher, false)).toContain('mozilla.org/MPL/2.0');
			expect(texts(lang, publisher, true)).toContain('github.com/BaptGosse/OpenStentor/issues');
			expect(texts(lang, publisher, true)).toContain('blob/main/TRADEMARKS.md');
		}
	}
});

test('the contact is the e-mail address when there is one, and says so when there is none', () => {
	for (const lang of ['en', 'fr'] as const) {
		expect(texts(lang, WITH_MAIL, false)).toContain('project@example.org');
		expect(texts(lang, NAMED, false)).not.toContain('project@example.org');
		expect(texts(lang, NAMED, false)).not.toMatch(/undefined|null/);
	}
});

test('the production build refuses a site that nobody can write to', () => {
	expect(contactProblem(PRIVATE, NAMED)).toContain('src/lib/legal/publisher.ts');
	expect(contactProblem(PRIVATE, { form: 'anonymous' })).not.toBeNull();
	expect(contactProblem(PRIVATE, WITH_MAIL)).toBeNull();
	expect(contactProblem(PUBLIC, NAMED)).toBeNull();
});

test('the commands that name a private repository leave the documents, with the empty blocks that held them', () => {
	const text = ['Intro', '```', 'sha256sum -c SUMS', 'gh attestation verify f --repo BaptGosse/OpenStentor', '```', '## Nix', '```', 'nix run github:BaptGosse/OpenStentor', '```', 'End'].join('\n');
	const hidden = withoutRepository(text, false);
	expect(hidden).not.toContain('BaptGosse');
	expect(hidden).toContain('sha256sum -c SUMS');
	expect(hidden.match(/```/g)).toHaveLength(2);
	expect(withoutRepository(text, true)).toBe(text);
});

test('a notice written before the switch loses its links into a private repository, and the licence points to its public text', () => {
	const old = { ...notice('en', NAMED, false, PUBLIC), lead: 'See [the code](https://github.com/BaptGosse/OpenStentor/issues) and [the licence](https://github.com/BaptGosse/OpenStentor/blob/main/LICENSE).' };
	const shown = JSON.stringify(scrub(old, PRIVATE));
	expect(shown).not.toContain('github.com/BaptGosse');
	expect(shown).toContain('See the code and [the licence](https://www.mozilla.org/MPL/2.0/).');
	expect(scrub(old, PUBLIC)).toEqual(old);
});
