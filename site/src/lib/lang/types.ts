import type { Plural } from './plural.ts';
import type { AreaId } from '#lib/campaign/areas.ts';
import type { CheckState, Kind } from '#lib/campaign/types.ts';
import type { DocId } from '#lib/docs.ts';
import type { Bsd, Family, Processor, System } from '#lib/downloads.ts';
import type { FeatureState } from '#lib/parity.ts';
import type { Picture } from '#lib/screenshots.ts';
import type { ExtraId, TourId } from '#lib/screens.ts';
import type { ColourId, RoleId } from '#lib/identity/colours.ts';
import type { Scene } from '#lib/studio/scenes.ts';
import type { Library, Words } from '#lib/guides/types.ts';
import type { Write } from '#lib/legal/types.ts';
import type { Theme } from '#lib/theme.ts';
import type { ExampleId, Verdict } from '#lib/licence.ts';
import type { WorkId, WorkKind } from '#lib/credits.ts';

export type { Library, Words };

/** Every page that a language can offer. A page is offered in a language when its texts are done. */
export const PAGES = ['home', 'downloads', 'guides', 'features', 'tour', 'docs', 'tests', 'brand', 'legal', 'licence', 'credits'] as const;
export type PageId = (typeof PAGES)[number];

/** A page needs the texts of the pages it shows a part of. */
export const NEEDS: Partial<Record<PageId, PageId>> = { downloads: 'home' };

/** The words around every page: navigation, footer, language menu, errors, and the text of the picture shown with a link. */
export interface Chrome {
	features: string;
	/** The link to the tour of the application. */
	tour: string;
	docs: string;
	guides: string;
	linux: string;
	tests: string;
	download: string;
	main: string;
	more: string;
	motto: [string, string];
	story: string;
	/** The link to the page of the logo: after the story of the name, then in the footer. */
	brandStory: string;
	brand: string;
	skip: string;
	legal: string;
	/** The sentence about the licence, then its name, which is the link. */
	licence: [string, string];
	reserved: string;
	source: string;
	/** Said in the place of the link to the source code while it is not published. A language without it says it in English. */
	sourceSoon?: string;
	/** The link to the list of third-party works, in the footer. */
	thirdParty: string;
	/** The link to the page of the licence, in the footer. */
	licencePage: string;
	/** The titles of the four groups of links of the footer. */
	footer: Record<'app' | 'docs' | 'project' | 'legal', string>;
	/** Name of the menu of languages, and of the list of languages in the footer. */
	language: string;
	languages: string;
	/** Name of the menu of themes, then its three choices, one short word each: what the computer asks for, light, dark. */
	theme: string;
	themes: Record<Theme, string>;
	/** Name of the trail of links above a title. */
	breadcrumb: string;
	/** The link to the legal notice, when there is one. */
	legalNotice: string;
	/** Said of a link to a file of the repository, which is written in English. */
	english: string;
	/** What the picture shown with a link to the site says. */
	social: string;
	/** The line under the name on that picture: whose console it is. */
	byline: string;
	errors: {
		missing: { title: string; seo: string; text: string };
		failed: string;
		home: string;
	};
}

interface Chapter {
	title: string;
	text: string;
}

export interface HomeCopy {
	title: string;
	description: string;
	note: string;
	/** Whose design the console is, said where it first appears. */
	pictured: string;
	/** What the software is, in plain words. */
	plain: string;
	console: string;
	/** What the picture of the application shows. */
	screen: string;
	/** From one end of the film to the other. */
	film: { skip: string; again: string };
	/** The controls of the console for the keyboard and for screen readers. */
	controls: { record: string; fader: string; pad: string };
	scenes: Record<Scene, Chapter>;
	/** The four scenes of OBS that the pads put on air, and what is written on the one that is seen. */
	obs: { scenes: [string, string, string, string]; live: string };
	/** Under the words of the scene that sends the sound everywhere: where it goes and by what, the notice of a mark it names, the link to the guides. */
	everywhere: { places: [place: string, means: string][]; notice: string; guides: string };
	/** Names of the six channels that have a fader. */
	channels: string[];
}

export interface DownloadCopy {
	button: { plain: string; soon: string; file: string };
	title: string;
	text: string;
	soonText: string;
	/** Said instead of it while the source repository is private. A language without it says it in English. */
	soonPrivate?: string;
	unknownText: string;
	/** One plain sentence beside every file of a release below 1.0: what that makes it, and what to do. */
	beta: string;
	/** The same, in two words, under the button of the opening. */
	betaShort: string;
	system: string;
	family: string;
	/** The legend of the choice of a BSD system. */
	bsd: string;
	processor: string;
	systems: Record<System, string>;
	families: Record<Family, string>;
	bsds: Record<Bsd, string>;
	/** The field where a visitor types the name of the distribution. */
	distribution: string;
	distributionHint: string;
	/** Said when the distribution needs a recent enough base: {base} and {from}. */
	needsFrom: string;
	/** The command that installs the downloaded file. */
	install: { title: string; text: string };
	/** Nix has no file: its command and what it does. */
	nix: { title: string; text: string };
	/** Introduces the other files that suit the same machine. */
	more: string;
	processors: Record<Processor, string>;
	preparing: string;
	/** The repository of the distribution, right under the file: the recommended way. */
	repository: { title: string; text: string };
	/** The setup program of Windows, that holds the installer of each processor. */
	setup: string;
	/** The portable program and the archive of Windows, each with the one sentence that says when to take it. */
	portable: { exe: string; exeText: string; zip: string; zipText: string };
	/** The button of the Microsoft Store, shown beside the installer once the listing exists. */
	store: string;
	mac: string;
	/** Beside the command that installs a file for a BSD: what was tried, and with what. */
	bsdNote: string;
	arch: string;
	source: string;
	sourceText: string;
	checksum: string;
	copy: string;
	copied: string;
	next: string;
	steps: { title: string; text: string; code?: string }[];
	guide: string;
	every: string;
	needsScript: string;
	compatible: { title: string; rows: [string, string][]; state: string; features: string; tests: string };
}

/** The page of the downloads, apart from what it shares with the home page. */
export interface DownloadsPage {
	title: string;
	description: string;
	every: string;
	/** The line that names the release and its date. */
	released: string;
	notes: string;
	file: string;
	size: string;
	/** Titles of the groups of files. */
	groups: Record<'rpm' | 'deb' | 'any' | 'windows' | 'macos' | 'bsd' | 'source' | 'other', string>;
}

export type LookId = Exclude<Picture, 'channels' | 'channels-advanced'>;

export interface TourCopy {
	title: string;
	description: string;
	heading: string;
	lead: string;
	/** Titles above a picture: the application as it opens, then in advanced mode. */
	simple: string;
	advanced: string;
	/** Said once under the title of the advanced picture: what that mode adds on any page. */
	advancedNote: string;
	/** One page of the application each: its name, two sentences, and what its picture shows. */
	pages: Record<TourId, { title: string; text: string; alt: string }>;
	/** More pictures of one page, each with its title, a sentence and what it shows. */
	extras: Record<ExtraId, { title: string; text: string; alt: string }>;
}

export interface FeaturesCopy {
	title: string;
	description: string;
	heading: string;
	lead: string;
	/** The pictures of the application, each with its text. */
	looks: Record<LookId, { title: string; text: string; alt: string }>;
	today: string;
	point: string;
	state: string;
	all: string;
	states: Record<FeatureState, string>;
	search: string;
	shown: Plural;
	feature: string;
	stateIn: string;
	notes: string;
	simulator: string;
	/** Where the official tools offer a feature: the codes of the column are `console`, `app`, `both`, `none`, `state tree`, and `(help article)`. */
	where: Record<'console' | 'app' | 'both' | 'none' | 'tree' | 'article', string>;
	/** What the column of the firmware says, `{version}` standing for the number: a firmware, an app, the launch of the Duo, and the small notes. */
	since: Record<'launch' | 'firmware' | 'app' | 'duo' | 'beta' | 'persistent' | 'moreControl' | 'final', string>;
	nothing: string;
	leftOut: string;
}

/** The help: its index, the words around a page, and what each page of it says of itself. */
export interface DocsCopy {
	title: string;
	description: string;
	heading: string;
	guides: string;
	using: string;
	pages: Record<DocId, { description: string; summary: string }>;
	search: string;
	navigation: string;
	onThisPage: string;
	table: string;
	/** Said under the title while the first version is not out. `{name}` stands for the name of the software. */
	soon: string;
	/** The link to the English file of the repository. `{file}` stands for its name. */
	repository: string;
	results: { title: string; found: Plural; none: string; failed: string; in: string };
}

/** The page of the tests: the words around the figures, and the names of the areas the test book is made of. */
export interface TestsCopy {
	title: string;
	description: string;
	heading: string;
	/** The sentence under the title, by the number of checks. `{passed}`, `{failed}`, `{notRun}` and `{count}` stand for the figures. */
	none: Plural;
	overall: Plural;
	/** The last campaign: `{date}` and `{commit}`, the commit being a link when there is one. */
	last: string;
	log: string;
	areas: Record<AreaId, string>;
	area: string;
	table: string;
	kinds: Record<Kind, string>;
	states: Record<CheckState, string>;
	/** One state in a count: `{count}` stands for the number. */
	count: Record<CheckState, string>;
	key: string;
	noCheck: string;
	total: string;
	ofTotal: string;
	book: string;
	byKind: string;
	campaigns: { title: string; date: string; commit: string; passed: string; failed: string; notRun: string; share: string; empty: string };
	hardware: { title: string; text: string; date: string; console: string; firmware: string; passed: string; failed: string; skipped: string; empty: string };
	coverage: { title: string; crate: string; lines: string; of: string; empty: string };
}

/** The page of the logo: its story, its files, what may be done with them. */
export interface BrandCopy {
	title: string;
	description: string;
	/** On two lines. */
	heading: string;
	lead: string;
	/** The main button, which downloads everything, and the link that leads down to the files. */
	kit: string;
	choose: string;
	/** The story, one part for each turn of the knob. */
	steps: Record<'knob' | 'colours' | 'sound' | 'bars' | 'voice', { title: string; text: string }>;
	colours: { title: string; lead: string; text: string; press: string; copied: string; names: Record<ColourId, string>; roles: Record<RoleId, string> };
	typeface: { title: string; text: string; others: string; licence: string };
	files: {
		title: string;
		text: string;
		light: string;
		dark: string;
		/** A whole archive, the guidelines in two languages, and the values for a program. */
		everything: { name: string; use: string };
		guidelines: { name: string; fr: string; en: string };
		tokens: string;
		again: string;
		items: Record<'horizontal' | 'stacked' | 'mark' | 'small' | 'oneColour' | 'greyscale' | 'greyMark' | 'animated' | 'voice', { name: string; use: string }>;
	};
	rules: {
		title: string;
		space: { title: string; text: string };
		size: { title: string; text: string };
		name: { title: string; text: string };
		never: { title: string; items: Record<'recolour' | 'tilt' | 'stretch' | 'shadow' | 'close' | 'busy', string> };
	};
	/** What `TRADEMARKS.md` allows and what it keeps, in plain words. */
	rights: { title: string; text: string; may: { title: string; items: string[] }; ask: { title: string; items: string[] }; more: string; licence: string };
}

/** The page of the licence: what the MPL 2.0 gives and asks, what stays reserved, and cases of reuse. */
export interface LicenceCopy {
	title: string;
	description: string;
	heading: string;
	lead: string;
	/** One plain line: the page explains, the texts bind. */
	advice: string;
	mpl: {
		title: string;
		text: string;
		may: { title: string; items: string[] };
		asks: { title: string; text: string; items: string[] };
		not: { title: string; items: string[] };
	};
	/** What `TRADEMARKS.md` keeps: `{holder}` stands for the name of who holds it. */
	reserved: { title: string; text: string; items: string[]; tokens: string; consoles: string };
	examples: { title: string; text: string; verdicts: Record<Verdict, string>; cases: Record<ExampleId, { case: string; answer: string }> };
	/** The texts that bind, each a link, and the works of others. */
	texts: { title: string; licence: string; faq: string; trademarks: string; credits: string };
}

/** The page of the works by others that the pages carry. */
export interface CreditsCopy {
	title: string;
	description: string;
	heading: string;
	lead: string;
	/** The link to `licences.txt`, and what it holds. */
	download: string;
	downloadText: string;
	kinds: Record<WorkKind, string>;
	/** What each work does in the pages. */
	uses: Record<WorkId, string>;
	version: string;
	author: string;
	licence: string;
	source: string;
	/** The button that shows the notice of a work. */
	read: string;
	/** Said before the link to `CREDITS.md`, the list of the application. */
	app: string;
}

/** The legal notice: the last part of its address, and how it is written for a publisher. */
export interface LegalCopy {
	slug: string;
	write: Write;
}

export interface GuidesBundle {
	words: Words;
	library: Library;
	/** Heading of the list of guides, in a list of results. */
	indexTitle: string;
}

/** Everything a language says. */
export interface Messages {
	chrome: Chrome;
	home: { copy: HomeCopy; download: DownloadCopy };
	downloads: DownloadsPage;
	guides: GuidesBundle;
	features: FeaturesCopy;
	tour: TourCopy;
	docs: DocsCopy;
	tests: TestsCopy;
	brand: BrandCopy;
	legal: LegalCopy | null;
	licence: LicenceCopy;
	credits: CreditsCopy;
}

export interface Translation {
	messages: Messages;
	/** The pages whose texts are not translated yet: they are not offered in this language. */
	fallback: readonly PageId[];
}

/**
 * A language is its `chrome` and the pages it has translated: a missing text is a compile error.
 * A page not done yet is named in `fallback`: the texts of the folder stay as they were written in English, and the page is not offered.
 */
export const translation = (messages: Messages, fallback: readonly PageId[] = []): Translation => ({ messages, fallback });
