/** The kinds of works by others that the pages carry, in the order of the page. */
export const KINDS = ['typeface', 'library', 'picture'] as const;
export type WorkKind = (typeof KINDS)[number];

export const WORKS = ['radioCanada', 'onest', 'notoSansSC', 'three', 'svelte', 'kit', 'devalue', 'clsx', 'twemoji'] as const;
export type WorkId = (typeof WORKS)[number];

/** A work by others in the pages, as the page of third-party works shows it and `licences.txt` prints it. */
export interface Credit {
	id: WorkId;
	kind: WorkKind;
	name: string;
	/** The copy the site carries: a package and its version, or a repository and its tag. */
	version: string;
	author: string;
	licence: string;
	source: string;
	/** The notice its licence asks to keep with every copy. */
	text: string;
}
