import { expect, test } from 'bun:test';
import { existsSync, mkdirSync, mkdtempSync, readFileSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join } from 'node:path';
import { DAYS, keep } from '../campaign/keep.ts';

const folder = mkdtempSync(join(tmpdir(), 'openstentor-keep-'));
const kept = join(folder, 'kept');
const publication = (name: string, files: string[]) => {
	for (const file of files) {
		const path = join(folder, name, '_app/immutable', file);
		mkdirSync(dirname(path), { recursive: true });
		writeFileSync(path, file);
	}
	return join(folder, name);
};
const has = (build: string, file: string) => existsSync(join(build, '_app/immutable', file));

test('the files of earlier publications stay for a month after they were last part of the site', () => {
	const day = 86_400_000;
	expect(keep(publication('one', ['nodes/1.a.js', 'chunks/same.js']), kept, 0)).toEqual({ back: 0, gone: 0 });
	const two = publication('two', ['nodes/1.b.js', 'chunks/same.js']);
	expect(keep(two, kept, day)).toEqual({ back: 1, gone: 0 });
	expect(readFileSync(join(two, '_app/immutable/nodes/1.a.js'), 'utf8')).toBe('nodes/1.a.js');
	const three = publication('three', ['nodes/1.c.js']);
	expect(keep(three, kept, (DAYS + 0.5) * day)).toEqual({ back: 2, gone: 1 });
	expect([has(three, 'nodes/1.a.js'), has(three, 'nodes/1.b.js'), has(three, 'chunks/same.js')]).toEqual([false, true, true]);
});
