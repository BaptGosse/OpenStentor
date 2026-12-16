import type { Source } from '../config.ts';
import type { Publisher } from './publisher.ts';

/** Text is written with the marks of the guides: **words**, `code` and [words](target). */
export type Block = { p: string } | { ul: string[] } | { facts: [string, string][] };

export interface Section {
	/** The same in every language, so that a link to a part works in all of them. */
	id: string;
	title: string;
	blocks: Block[];
}

export interface Notice {
	title: string;
	seoTitle: string;
	description: string;
	lead: string;
	home: string;
	onThisPage: string;
	updated: string;
	/** Which language prevails. */
	languages: string;
	/** What the law asks for comes first, then what is useful to know. */
	sections: Section[];
}

/** Writes the notice for a publisher; `held` says whether the host holds what is not shown, `source` where the repository can be reached. */
export type Write = (publisher: Publisher, held: boolean, source: Source) => Notice;
