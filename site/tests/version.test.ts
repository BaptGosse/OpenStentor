import { expect, test } from 'bun:test';
import { existsSync, readFileSync } from 'node:fs';
import { fromApi, pretended, type ApiRelease, type ReleaseState } from '../src/lib/server/releases.ts';
import { versionFile, versionResponse } from '../src/lib/server/version.ts';

const api = (tag: string, published: string): ReleaseState => fromApi({ tag_name: tag, published_at: published, html_url: 'https://example.org/r', assets: [] } satisfies ApiRelease);

test('names the latest release and the day it was published, and nothing else', () => {
	expect(versionFile(api('v0.4.1', '2026-12-18T09:00:00Z'))).toEqual({ version: '0.4.1', date: '2026-12-18' });
	expect(versionFile(api('0.10.0', '2027-01-02T23:59:59Z'))).toEqual({ version: '0.10.0', date: '2027-01-02' });
	const state = pretended('tests/fixtures/release-0.1.0.json', false);
	expect(state && versionFile(state)).toEqual({ version: '0.1.0', date: '2026-12-18' });
});

test('says nothing while no release is known', () => {
	expect(versionFile({ status: 'none' })).toEqual({ version: null, date: null });
	expect(versionFile({ status: 'unknown' })).toEqual({ version: null, date: null });
});

test('never offers a tag that the application could not compare as numbers', () => {
	for (const tag of ['v1.0.0-rc1', 'nightly', 'v1.2.3.4.5', 'v1..2', 'v1.2+build', 'v12345678901.0']) {
		expect(versionFile(api(tag, '2026-12-18T09:00:00Z'))).toEqual({ version: null, date: null });
	}
	expect(versionFile(api('v1.0.0', 'yesterday'))).toEqual({ version: null, date: null });
});

test('is a small JSON file with exactly two keys', async () => {
	const response = versionResponse(api('v0.4.1', '2026-12-18T09:00:00Z'));
	expect(response.headers.get('content-type')).toContain('application/json');
	const text = await response.text();
	expect(text.length).toBeLessThan(200);
	expect(JSON.parse(text)).toEqual({ version: '0.4.1', date: '2026-12-18' });
	expect(text).toBe('{"version":"0.4.1","date":"2026-12-18"}');
});

const built = existsSync('build/index.html');

test.skipIf(!built)('the build holds version.json beside robots.txt', () => {
	const file = JSON.parse(readFileSync('build/version.json', 'utf8')) as Record<string, unknown>;
	expect(Object.keys(file).sort()).toEqual(['date', 'version']);
	if (file['version'] !== null) {
		expect(file['version']).toMatch(/^\d+(\.\d+){0,3}$/);
		expect(file['date']).toMatch(/^\d{4}-\d{2}-\d{2}$/);
	}
	expect(existsSync('build/robots.txt')).toBe(true);
});
