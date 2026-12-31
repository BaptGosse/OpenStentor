import { readFileSync } from 'node:fs';
import { describe, expect, test } from 'bun:test';
import { REPOSITORY_BASE_URL, REPOSITORY_ID, REPOSITORY_KEY_FINGERPRINT, repositoryGuide } from '../src/lib/repositories.ts';

const root = new URL('../../', import.meta.url);
const read = (path: string) => readFileSync(new URL(path, root), 'utf8');
const families = ['fedora', 'debian', 'arch', 'suse', 'rhel'] as const;
const languages = ['fr', 'de', 'nl', 'it', 'es', 'zh', 'ru', 'da'];

describe('repository commands', () => {
	test('every family has two commands that use the one address', () => {
		for (const family of families) {
			const guide = repositoryGuide(family);
			expect(guide?.steps).toHaveLength(2);
			expect(guide?.steps[0]).toContain(REPOSITORY_BASE_URL);
		}
	});

	test('every family gets the package that carries the address and the key', () => {
		for (const family of families) expect(repositoryGuide(family)?.steps.join('\n')).toContain(`${REPOSITORY_ID}-release`);
	});

	test('no repository for the other distributions', () => {
		expect(repositoryGuide('other')).toBeNull();
	});

	test('each rpm family has a tree of its own', () => {
		const trees = (['fedora', 'suse', 'rhel'] as const).map((family) => /eu\/([a-z0-9-]+)\//.exec(repositoryGuide(family)?.steps[0] ?? '')?.[1]);
		expect(trees).toEqual(['rpm', 'rpm-suse', 'rpm-el10']);
	});

	test('Arch trusts the fingerprint of the project', () => {
		expect(repositoryGuide('arch')?.steps[0]).toContain(`--lsign-key ${REPOSITORY_KEY_FINGERPRINT}`);
	});

	test('the address is the one of settings.env, without a trailing slash', () => {
		expect(REPOSITORY_BASE_URL.endsWith('/')).toBe(false);
		expect(read('packaging/repository/settings.env')).toContain(`\nSHARED_BASE_URL=${REPOSITORY_BASE_URL}\n`);
	});

	test('the README and the guide of every language give these commands, and never the former address', () => {
		for (const path of ['README.md', 'docs/install.md', ...languages.map((language) => `site/src/lib/lang/${language}/docs/install.md`)]) {
			const text = read(path);
			for (const family of families) expect(text).toContain(`\`\`\`\n${repositoryGuide(family)?.steps.join('\n')}\n\`\`\``);
			expect(text).not.toMatch(/openstentor\.baptgosse\.eu\/(rpm|deb|arch)\//);
		}
	});
});
