/** The pages of the help, in the order they are listed. Each has a file in English in `docs/` and one in each language in `src/lib/lang/<code>/docs/`. */
export const DOCS = ['install', 'automation', 'platforms'] as const;
export type DocId = (typeof DOCS)[number];

export const isDoc = (value: string): value is DocId => (DOCS as readonly string[]).includes(value);

/** Pages of the repository that were once pages of the site: their old addresses lead to the file. */
export const RETIRED: Record<string, string> = {
	'reference-values': 'docs/reference-values.md',
	contributing: 'CONTRIBUTING.md',
	translating: 'docs/translating.md'
};
