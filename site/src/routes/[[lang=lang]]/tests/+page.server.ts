import { error } from '@sveltejs/kit';
import { isArea, type AreaId } from '#lib/campaign/areas.ts';
import { loadBook, loadCampaigns, loadHardware, loadSessions } from '#lib/campaign/load.ts';
import { evaluateBook, tally } from '#lib/campaign/match.ts';
import { KINDS, type CheckState, type Kind } from '#lib/campaign/types.ts';
import { CODES, DEFAULT } from '#lib/lang/languages.ts';
import { testsPath } from '#lib/lang/paths.ts';
import { alternates, messagesOf, offers } from '#lib/server/messages.ts';
import type { EntryGenerator, PageServerLoad } from './$types';

export const entries: EntryGenerator = async () => {
	const found = await Promise.all(CODES.map(async (code) => ((await offers(code, 'tests')) ? { lang: code === DEFAULT ? '' : code } : null)));
	return found.filter((entry) => entry !== null);
};

export interface Count extends Record<CheckState, number> {
	total: number;
}

const counts = (states: CheckState[]): Count => ({ passed: states.filter((s) => s === 'passed').length, failed: states.filter((s) => s === 'failed').length, 'not-run': states.filter((s) => s === 'not-run').length, total: states.length });

/** The figures of the page: the lines of the test book are counted and never sent, only their results are. */
export const load: PageServerLoad = async ({ params }) => {
	const lang = params.lang ?? DEFAULT;
	if (!(await offers(lang, 'tests'))) error(404, 'No such page');
	const epics = loadBook();
	const campaigns = loadCampaigns();
	const latest = campaigns[0];
	const results = evaluateBook(epics, [...(latest?.runs ?? []), ...loadHardware(epics)]);
	const state = (id: string): CheckState => results.get(id)?.state ?? 'not-run';
	return {
		areas: epics.map((epic) => {
			if (!isArea(epic.number)) throw new Error(`${epic.file}: area ${epic.number} has no name: add it to src/lib/campaign/areas.ts and to the tests of each language`);
			return {
				id: epic.number as AreaId,
				file: epic.file,
				all: counts(epic.checks.map((c) => state(c.id))),
				kinds: Object.fromEntries(KINDS.map((kind) => [kind, counts(epic.checks.filter((c) => c.kind === kind).map((c) => state(c.id)))])) as Record<Kind, Count>
			};
		}),
		kinds: Object.fromEntries(KINDS.map((kind) => [kind, counts(epics.flatMap((e) => e.checks).filter((c) => c.kind === kind).map((c) => state(c.id)))])) as Record<Kind, Count>,
		total: tally(results.values()),
		latest: latest ? { id: latest.id, date: latest.date, commit: latest.commit, runUrl: latest.runUrl, coverage: latest.coverage } : null,
		campaigns: campaigns.map(({ id, date, commit, runUrl, tally: figures }) => ({ id, date, commit, runUrl, ...figures })),
		sessions: loadSessions(epics),
		tests: (await messagesOf(lang)).tests,
		alternates: await alternates('tests', testsPath)
	};
};
