import { existsSync } from 'node:fs';
import { loadBook, loadCampaigns, loadHardware } from '#lib/campaign/load.ts';
import { evaluateBook, tally } from '#lib/campaign/match.ts';
import { inline } from '#lib/server/markdown.ts';

/** A line can match a whole test suite: the page shows the failures, then this many tests. */
const SHOWN_RUNS = 60;

export function load() {
	const epics = loadBook();
	const campaigns = loadCampaigns();
	const latest = campaigns[0];
	const hasImage = (name: string) => latest !== undefined && existsSync(`static/evidence/${latest.id}/${name}`);
	const results = evaluateBook(epics, [...(latest?.runs ?? []), ...loadHardware(epics)]);

	return {
		epics: epics.map((epic) => ({
			number: epic.number,
			title: epic.title,
			file: epic.file,
			checks: epic.checks.map((check) => {
				const result = results.get(check.id) ?? { state: 'not-run' as const, runs: [] };
				const runs = result.runs.toSorted((a, b) => Number(b.outcome === 'failed') - Number(a.outcome === 'failed'));
				return {
					id: check.id,
					kind: check.kind,
					check: inline(check.check),
					expected: inline(check.expected),
					line: check.line,
					state: result.state,
					note: result.note ?? '',
					ms: runs.reduce<number | null>((sum, r) => (r.ms === null ? sum : (sum ?? 0) + r.ms), null),
					runs: runs.slice(0, SHOWN_RUNS).map((r) => ({ ...r, evidence: (r.evidence ?? []).filter(hasImage) })),
					hidden: Math.max(0, runs.length - SHOWN_RUNS)
				};
			})
		})),
		total: tally(results.values()),
		latest: latest ? { id: latest.id, date: latest.date, commit: latest.commit, runUrl: latest.runUrl, coverage: latest.coverage } : null,
		campaigns: campaigns.map(({ id, date, commit, runUrl, tally: counts }) => ({ id, date, commit, runUrl, ...counts }))
	};
}
