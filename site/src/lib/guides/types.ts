/** The guides, in the order they are listed. */
export const GUIDES = ['linux', 'detect', 'pads', 'recordings', 'faders', 'virtual', 'obs', 'phone', 'radio', 'network', 'intercom', 'guest'] as const;
export type GuideId = (typeof GUIDES)[number];

/**
 * Text is written with two marks only: `code` between backticks, and [words](target) for a link.
 * A target is an address, `guide:<id>`, or one of `home`, `features`, `downloads`, `docs`, `licences`, `docs:<page>`, each with an optional #anchor.
 */
export type Block =
	| { p: string }
	| { ul: string[] }
	| { ol: string[] }
	| { code: string }
	| { note: string }
	| { table: { head: string[]; rows: string[][] } };

export interface Section {
	id: string;
	title: string;
	blocks: Block[];
}

export interface Guide {
	/** Last segment of the address. */
	slug: string;
	/** Heading of the page. */
	title: string;
	/** Title of the page in a list of results, without the name of the site. */
	seoTitle: string;
	description: string;
	/** What the page is about, in two lines, for the lists. */
	summary: string;
	lead: string;
	sections: Section[];
	questions: [string, string][];
	/** Who wrote the page, when and with what it was checked: only what the project can prove. Shown under the date. */
	credit?: string;
	/** Day the guide was first put online; without it, the day of the last check. */
	published?: string;
	/** Day of the last check against the console and the sources, as written in the structured data. */
	modified: string;
}

export interface Words {
	guides: string;
	guidesIntro: string;
	home: string;
	onThisPage: string;
	questions: string;
	related: string;
	/** The sentence that gives the day of the last check, as a long date. */
	checkedOn: string;
	independence: string;
	more: string;
	moreText: string;
	status: string;
	back: string;
}

export type Library = Record<GuideId, Guide>;
