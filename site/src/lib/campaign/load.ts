import { existsSync, readdirSync, readFileSync } from 'node:fs';
import { join, resolve } from 'node:path';
import { parseBook } from './book.ts';
import { latestHardware, parseHardware } from './reports.ts';
import type { Campaign, Epic, HardwareSession, Outcome, Run } from './types.ts';

/** Root of the repository: every command of the site runs from `site/`. */
export const ROOT = resolve(process.env['OPENSTENTOR_ROOT'] ?? '..');
/** Checkout of the data branch, see docs/tests/README.md. */
export const DATA = resolve(process.env['OPENSTENTOR_RESULTS'] ?? 'data');

export function loadBook(): Epic[] {
	const dir = join(ROOT, 'docs/tests');
	return parseBook(
		readdirSync(dir)
			.filter((name) => name.endsWith('.md') && name !== 'README.md')
			.sort()
			.map((name) => ({ file: `docs/tests/${name}`, source: readFileSync(join(dir, name), 'utf8') }))
	);
}

export function loadHardware(epics: Epic[]): Run[] {
	const dir = join(ROOT, 'docs/tests/results/hardware');
	if (!existsSync(dir)) return [];
	const known = new Set(epics.flatMap((e) => e.checks).filter((c) => c.kind === 'hardware').map((c) => c.id));
	return latestHardware(
		readdirSync(dir)
			.filter((name) => /\.(ya?ml|json)$/.test(name) && !name.startsWith('_'))
			.sort()
			.flatMap((name) => parseHardware(`docs/tests/results/hardware/${name}`, readFileSync(join(dir, name), 'utf8'), known))
	);
}

/** Campaigns of the data branch, most recent first. */
export function loadCampaigns(): Campaign[] {
	const dir = join(DATA, 'campaigns');
	if (!existsSync(dir)) return [];
	return readdirSync(dir)
		.filter((name) => name.endsWith('.json'))
		.map((name) => {
			const campaign = JSON.parse(readFileSync(join(dir, name), 'utf8')) as Campaign;
			if (campaign.format !== 'openstentor-campaign' || campaign.version !== 1) {
				throw new Error(`${join(dir, name)}: unknown campaign format`);
			}
			return campaign;
		})
		.sort((a, b) => b.date.localeCompare(a.date));
}

export interface Session extends Pick<HardwareSession, 'date' | 'console' | 'firmware'> {
	counts: Record<Outcome, number>;
}

/** The sessions on a real console, one for each file, most recent first, with what each says. */
export function loadSessions(epics: Epic[]): Session[] {
	const dir = join(ROOT, 'docs/tests/results/hardware');
	if (!existsSync(dir)) return [];
	const known = new Set(epics.flatMap((e) => e.checks).filter((c) => c.kind === 'hardware').map((c) => c.id));
	return readdirSync(dir)
		.filter((name) => /\.(ya?ml|json)$/.test(name) && !name.startsWith('_'))
		.sort()
		.map((name) => {
			const runs = parseHardware(`docs/tests/results/hardware/${name}`, readFileSync(join(dir, name), 'utf8'), known);
			const { date = '', console = '', firmware = '' } = runs[0]?.session ?? {};
			const counts: Record<Outcome, number> = { passed: 0, failed: 0, skipped: 0 };
			for (const run of runs) counts[run.outcome]++;
			return { date, console, firmware, counts };
		})
		.sort((a, b) => b.date.localeCompare(a.date));
}
