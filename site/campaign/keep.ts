/**
 * Keeps the scripts and styles of the last publications next to the new ones, so that a page left open, or remembered
 * by a phone, still finds its files. Each publication replaces the whole site: without this they would be gone.
 * Usage: bun campaign/keep.ts BUILD_FOLDER KEPT_FOLDER
 */
import { copyFileSync, existsSync, mkdirSync, readdirSync, readFileSync, rmSync, statSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';

export const DAYS = 30;
const FOLDER = '_app/immutable';

const copy = (from: string, to: string) => {
	mkdirSync(dirname(to), { recursive: true });
	copyFileSync(from, to);
};

/** Returns how many files of earlier publications were put back, and how many were let go. */
export function keep(build: string, kept: string, now = Date.now()): { back: number; gone: number } {
	const index = join(kept, 'seen.json');
	const seen: Record<string, number> = existsSync(index) ? JSON.parse(readFileSync(index, 'utf8')) : {};
	const present = readdirSync(join(build, FOLDER), { recursive: true, encoding: 'utf8' }).filter((file) => statSync(join(build, FOLDER, file)).isFile());
	for (const file of present) {
		seen[file] = now;
		copy(join(build, FOLDER, file), join(kept, 'files', file));
	}
	let [back, gone] = [0, 0];
	for (const [file, date] of Object.entries(seen)) {
		const source = join(kept, 'files', file);
		if (present.includes(file)) continue;
		if (now - date > DAYS * 86_400_000 || !existsSync(source)) {
			rmSync(source, { force: true });
			delete seen[file];
			gone++;
		} else {
			copy(source, join(build, FOLDER, file));
			back++;
		}
	}
	writeFileSync(index, JSON.stringify(seen));
	return { back, gone };
}

if (import.meta.main) {
	const [build, kept] = process.argv.slice(2);
	if (!build || !kept) throw new Error('Usage: bun campaign/keep.ts BUILD_FOLDER KEPT_FOLDER');
	const { back, gone } = keep(build, kept);
	console.log(`${back} files of earlier publications kept, ${gone} let go`);
}
