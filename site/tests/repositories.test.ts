import { describe, expect, test } from 'bun:test';
import { REPOSITORY_BASE_URL, REPOSITORY_KEY_FINGERPRINT, repositoryGuide } from '../src/lib/repositories.ts';

describe('repository commands', () => {
	test('the three families have two commands that use the one address', () => {
		for (const family of ['fedora', 'debian', 'arch']) {
			const guide = repositoryGuide(family);
			expect(guide?.steps).toHaveLength(2);
			expect(guide?.steps[0]).toContain(REPOSITORY_BASE_URL);
		}
	});

	test('no repository for the other distributions', () => {
		expect(repositoryGuide('other')).toBeNull();
	});

	test('Arch trusts the fingerprint of the project', () => {
		expect(repositoryGuide('arch')?.steps[0]).toContain(`--lsign-key ${REPOSITORY_KEY_FINGERPRINT}`);
	});

	test('the address has no trailing slash', () => {
		expect(REPOSITORY_BASE_URL.endsWith('/')).toBe(false);
	});
});
