import { readFileSync } from 'node:fs';
import { KINDS, type Credit, type WorkId, type WorkKind } from '#lib/credits.ts';

interface Work {
	id: WorkId;
	kind: WorkKind;
	/** The heading of its notice in `licences.txt`. */
	name: string;
	title: string;
	author: string;
	licence: string;
	source: string;
}

const OFL = 'SIL Open Font License 1.1';
const MIT = 'MIT License';

/** What the pages carry that others wrote, with the licence file each one ships. */
export const COMPONENTS = [
	{ id: 'radioCanada', kind: 'typeface', name: 'Radio Canada (typeface)', title: 'Radio Canada', folder: '@fontsource-variable/radio-canada', file: 'LICENSE', author: 'The Radio-Canada Project Authors', licence: OFL, source: 'https://github.com/cbcrc/radiocanadafonts' },
	{ id: 'onest', kind: 'typeface', name: 'Onest (typeface of the Russian pages)', title: 'Onest', folder: '@fontsource-variable/onest', file: 'LICENSE', author: 'The Onest Project Authors', licence: OFL, source: 'https://github.com/simpals/onest' },
	{ id: 'three', kind: 'library', name: 'three.js', title: 'three.js', folder: 'three', file: 'LICENSE', author: 'three.js authors', licence: MIT, source: 'https://github.com/mrdoob/three.js' },
	{ id: 'svelte', kind: 'library', name: 'Svelte', title: 'Svelte', folder: 'svelte', file: 'LICENSE.md', author: 'Svelte contributors', licence: MIT, source: 'https://github.com/sveltejs/svelte' },
	{ id: 'kit', kind: 'library', name: 'SvelteKit', title: 'SvelteKit', folder: '@sveltejs/kit', file: 'LICENSE', author: 'SvelteKit contributors', licence: MIT, source: 'https://github.com/sveltejs/kit' },
	{ id: 'devalue', kind: 'library', name: 'devalue', title: 'devalue', folder: 'devalue', file: 'LICENSE', author: 'devalue contributors', licence: MIT, source: 'https://github.com/sveltejs/devalue' },
	{ id: 'clsx', kind: 'library', name: 'clsx', title: 'clsx', folder: 'clsx', file: 'license', author: 'Luke Edwards', licence: MIT, source: 'https://github.com/lukeed/clsx' }
] as const satisfies readonly (Work & { folder: string; file: string })[];

/** The commit of google/fonts that `campaign/fonts.ts` takes Noto Sans SC from. */
export const NOTO_COMMIT = 'a85815a42757630ce188fdad368c2dfc444d4773';
/** The tag of Twemoji that `assets/flags/CREDITS.md` names. */
export const TWEMOJI_TAG = 'v17.0.3';

/** Works that no package carries: a licence file kept in `licences/`, with the name and what it is used for. */
export const KEPT = [
	{
		id: 'notoSansSC',
		kind: 'typeface',
		name: 'Noto Sans SC (typeface of the Chinese pages, cut to the characters used)',
		title: 'Noto Sans SC',
		file: 'licences/NotoSansSC-OFL.txt',
		version: `google/fonts ${NOTO_COMMIT.slice(0, 7)}`,
		author: 'Adobe',
		licence: OFL,
		source: `https://github.com/google/fonts/tree/${NOTO_COMMIT}/ofl/notosanssc`
	},
	{
		id: 'twemoji',
		kind: 'picture',
		name: 'Twemoji (flags of the menu of languages)',
		title: 'Twemoji',
		file: 'licences/Twemoji-flags.txt',
		version: `jdecked/twemoji ${TWEMOJI_TAG}`,
		author: 'Twitter, Inc. and other contributors',
		licence: 'Creative Commons Attribution 4.0',
		source: `https://github.com/jdecked/twemoji/tree/${TWEMOJI_TAG}/assets/svg`
	}
] as const satisfies readonly (Work & { file: string; version: string })[];

const RULE = '='.repeat(78);

interface Read {
	work: Work;
	/** The version printed after the name in `licences.txt`: only a package has one there. */
	printed: string | null;
	version: string;
	text: string;
}

/** Every work with its version and its notice, read from the installed packages so that they match the build. */
function read(): Read[] {
	const packages = COMPONENTS.map((work): Read => {
		const { version } = JSON.parse(readFileSync(`node_modules/${work.folder}/package.json`, 'utf8')) as { version: string };
		return { work, printed: version, version: `${work.folder} ${version}`, text: readFileSync(`node_modules/${work.folder}/${work.file}`, 'utf8').trim() };
	});
	const kept = KEPT.map((work): Read => ({ work, printed: null, version: work.version, text: readFileSync(work.file, 'utf8').trim() }));
	return [...packages, ...kept];
}

/** The works of the page of third-party works: by kind, then by name. */
export function credits(): Credit[] {
	return read()
		.map(({ work, version, text }) => ({ id: work.id, kind: work.kind, name: work.title, version, author: work.author, licence: work.licence, source: work.source, text }))
		.sort((a, b) => KINDS.indexOf(a.kind) - KINDS.indexOf(b.kind) || a.name.localeCompare(b.name, 'en', { sensitivity: 'base' }));
}

/** The notices their licences ask to keep with every copy, in one text file. */
export function licences(): string {
	const parts = read().map(({ work, printed, text }) => `${RULE}\n${printed ? `${work.name} ${printed}` : work.name}\n${RULE}\n\n${text}\n`);
	return `The pages of this site contain the following works, each under its own licence.\n\n${parts.join('\n')}`;
}
