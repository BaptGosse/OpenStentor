import { error } from '@sveltejs/kit';
import { docs } from '#lib/server/docs.ts';
import type { EntryGenerator, PageServerLoad } from './$types';

/** A sentence or two that fit a result page, cut at a word. */
function describe(text: string): string {
	const flat = text.replace(/\s+/g, ' ').trim();
	if (flat.length <= 158) return flat;
	return `${flat.slice(0, 157).replace(/[\s,;:.\-]*\S*$/, '')}…`;
}

const DESCRIPTIONS: Record<string, string> = {
	install: 'Install OpenStentor on Linux: the package for Fedora, Debian or Arch, an AppImage, Flatpak or Nix, then the setting that keeps the console from freezing.',
	platforms: 'Which systems and processors OpenStentor is built for, what differs on Linux, Windows, macOS and BSD, and what has been tried with a real console so far.',
	automation: 'Script the RØDECaster Pro II with OpenStentor: command line, local socket, WebSocket, OSC and MIDI, with examples for the shell, Python, OBS and Stream Deck.',
	'reference-values': 'The numbers, names and options that RØDE documents for the RØDECaster Pro II and the Duo, each with its source, and what it leaves unpublished.',
	contributing: 'How to contribute to OpenStentor: the layout of the code, the rules for protocol facts, tests and commits, and how to build the application quickly.'
};

export const entries: EntryGenerator = () => docs().map(({ slug }) => ({ slug }));

export const load: PageServerLoad = ({ params }) => {
	const page = docs().find((d) => d.slug === params.slug.replace(/\/$/, ''));
	if (!page) error(404, 'No such page');
	const { title, html, headings, file, sections } = page;
	return { slug: page.slug, title, html, file, description: DESCRIPTIONS[page.slug] ?? describe(sections[0]?.text ?? title), contents: headings.filter((h) => h.depth === 2) };
};
