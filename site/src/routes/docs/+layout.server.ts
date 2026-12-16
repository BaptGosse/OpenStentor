import { docs } from '#lib/server/docs.ts';

function summary(text: string): string {
	return text.length <= 180 ? text : `${text.slice(0, 180).replace(/\W*\s+\S*$/, '')}…`;
}

export const load = () => ({
	pages: docs().map(({ slug, title, group, sections }) => ({ slug, title, group, summary: summary(sections[0]?.text ?? '') }))
});
