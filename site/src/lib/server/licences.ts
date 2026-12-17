import { readFileSync } from 'node:fs';

/** What the pages carry that others wrote, with the licence file each one ships. */
export const COMPONENTS = [
	{ name: 'Radio Canada (typeface)', folder: '@fontsource-variable/radio-canada', file: 'LICENSE' },
	{ name: 'Onest (typeface of the Russian pages)', folder: '@fontsource-variable/onest', file: 'LICENSE' },
	{ name: 'three.js', folder: 'three', file: 'LICENSE' },
	{ name: 'Svelte', folder: 'svelte', file: 'LICENSE.md' },
	{ name: 'SvelteKit', folder: '@sveltejs/kit', file: 'LICENSE' },
	{ name: 'devalue', folder: 'devalue', file: 'LICENSE' },
	{ name: 'clsx', folder: 'clsx', file: 'license' }
] as const;

/** Works that no package carries: a licence file kept in `licences/`, with the name and what it is used for. */
export const KEPT = [
	{ name: 'Noto Sans SC (typeface of the Chinese pages, cut to the characters used)', file: 'licences/NotoSansSC-OFL.txt' },
	{ name: 'Twemoji (flags of the menu of languages)', file: 'licences/Twemoji-flags.txt' }
] as const;

const RULE = '='.repeat(78);

/** The notices their licences ask to keep with every copy, read from the installed packages so that they match the build. */
export function licences(): string {
	const parts = COMPONENTS.map(({ name, folder, file }) => {
		const { version } = JSON.parse(readFileSync(`node_modules/${folder}/package.json`, 'utf8')) as { version: string };
		return `${RULE}\n${name} ${version}\n${RULE}\n\n${readFileSync(`node_modules/${folder}/${file}`, 'utf8').trim()}\n`;
	});
	const kept = KEPT.map(({ name, file }) => `${RULE}\n${name}\n${RULE}\n\n${readFileSync(file, 'utf8').trim()}\n`);
	return `The pages of this site contain the following works, each under its own licence.\n\n${[...parts, ...kept].join('\n')}`;
}
