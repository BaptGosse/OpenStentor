import { readFileSync } from 'node:fs';

/** What the pages carry that others wrote, with the licence file each one ships. */
export const COMPONENTS = [
	{ name: 'Radio Canada (typeface)', folder: '@fontsource-variable/radio-canada', file: 'LICENSE' },
	{ name: 'three.js', folder: 'three', file: 'LICENSE' },
	{ name: 'Svelte', folder: 'svelte', file: 'LICENSE.md' },
	{ name: 'SvelteKit', folder: '@sveltejs/kit', file: 'LICENSE' },
	{ name: 'devalue', folder: 'devalue', file: 'LICENSE' },
	{ name: 'clsx', folder: 'clsx', file: 'license' }
] as const;

const RULE = '='.repeat(78);

/** The notices their licences ask to keep with every copy, read from the installed packages so that they match the build. */
export function licences(): string {
	const parts = COMPONENTS.map(({ name, folder, file }) => {
		const { version } = JSON.parse(readFileSync(`node_modules/${folder}/package.json`, 'utf8')) as { version: string };
		return `${RULE}\n${name} ${version}\n${RULE}\n\n${readFileSync(`node_modules/${folder}/${file}`, 'utf8').trim()}\n`;
	});
	return `The pages of this site contain the following works, each under its own licence.\n\n${parts.join('\n')}`;
}
