import { COMPATIBLE, NAME } from '#lib/brand.ts';
import type { DocsCopy } from '../types.ts';

export const DOCS: DocsCopy = {
	title: `${NAME} help: guides, installation and automation`,
	description: `Guides for the ${COMPATIBLE} on Linux, how to install and use ${NAME}, which systems it runs on, and how to automate it with scripts.`,
	heading: 'Help',
	guides: 'Guides',
	using: 'Using it',
	pages: {
		install: {
			description: `Install ${NAME} on Linux: the package for Fedora, Debian or Arch, an AppImage, Flatpak or Nix, then the setting that keeps the console from freezing.`,
			summary: 'Packages, repositories and files for each system, access to the console, and the freeze protection.'
		},
		automation: {
			description: `Script the ${COMPATIBLE} with ${NAME}: command line, local socket, WebSocket, OSC and MIDI, with examples for the shell, Python, OBS and Stream Deck.`,
			summary: 'Command line, local socket, WebSocket, OSC and MIDI, with examples for the shell, Python, OBS and Stream Deck.'
		},
		platforms: {
			description: `Which systems and processors ${NAME} is built for, what differs on Linux, Windows, macOS and BSD, and what has been tried with a real console so far.`,
			summary: 'The systems and processors it is built for, what differs between them, and what has been tried on a real console.'
		}
	},
	search: 'Search the help',
	navigation: 'Help',
	onThisPage: 'On this page',
	table: 'Table',
	soon: `${NAME} is not out yet. This page is written for its first version: the files, the commands and the repositories it names do not work before.`,
	repository: '{file} in the repository',
	results: {
		title: 'Search',
		found: { one: '{count} section for “{query}”', other: '{count} sections for “{query}”' },
		none: 'Nothing contains “{query}”.',
		failed: 'The search index could not be loaded. Type again to retry.',
		in: 'in {page}'
	}
};
