import { page } from '$app/state';
import { kept } from '#lib/keep.ts';
import { chooseLanguage, LANGUAGE_KEY } from './choose.ts';
import { DEFAULT, LANGUAGES } from './languages.ts';
import { neutralLink, neutralOf } from './neutral.ts';
import { basePath, href } from './resolve.ts';

/**
 * Puts the neutral address in the bar once the page of a language is there, with its query and its anchor, when the neutral address would show this
 * same page to this same visitor. The router is left alone: its `page.url` keeps the real address, and so do the links and the tags of the page.
 */
export function showNeutral(): void {
	const { lang, alternates } = page.data;
	const preferences = navigator.languages?.length ? navigator.languages : [navigator.language];
	const neutral = neutralOf(lang, alternates, kept(LANGUAGE_KEY), preferences, LANGUAGES, DEFAULT);
	const own = alternates?.[lang];
	if (!neutral || !own || location.pathname !== new URL(href(own), location.origin).pathname) return;
	try {
		history.replaceState(history.state, '', `${href(neutral)}${location.search}${location.hash}`);
	} catch {
		return;
	}
}

/** A page that the browser kept in memory, and shows again with Back, is loaded again when another language has been chosen since. */
export function keepLanguage({ persisted }: PageTransitionEvent): void {
	const { lang, alternates } = page.data;
	const neutral = alternates?.[DEFAULT];
	if (!persisted || !neutral || location.pathname !== new URL(href(neutral), location.origin).pathname) return;
	const preferences = navigator.languages?.length ? navigator.languages : [navigator.language];
	const offered = Object.keys(alternates).filter((code) => code !== DEFAULT);
	if (chooseLanguage(preferences, offered, kept(LANGUAGE_KEY), LANGUAGES, DEFAULT) !== lang) location.reload();
}

/** The address of its own language behind each link that shows the neutral one. */
const behind = new WeakMap<HTMLAnchorElement, string>();

/** Whether a neutral address shows this visitor the language of this page. */
function read(): boolean {
	const { lang, live } = page.data;
	const preferences = navigator.languages?.length ? navigator.languages : [navigator.language];
	return lang !== DEFAULT && chooseLanguage(preferences, live, kept(LANGUAGE_KEY), LANGUAGES, DEFAULT) === lang;
}

function dress(link: HTMLAnchorElement): void {
	const given = link.getAttribute('href');
	if (!given || link.hreflang || link.origin !== location.origin) return;
	const neutral = neutralLink(link.pathname.slice(basePath().length), page.data.lang, page.data.neutral);
	if (!neutral) return;
	behind.set(link, given);
	link.setAttribute('href', `${href(neutral)}${link.search}${link.hash}`);
}

/** Every link of the page says the address that the bar will show. The pages keep theirs in the file that the search engines read. */
export function dressLinks(): void {
	if (read()) for (const link of document.querySelectorAll<HTMLAnchorElement>('a[href]')) dress(link);
}

/**
 * Keeps the links so: one that comes later is dressed when the pointer or the keyboard reaches it, and a click goes straight to the page of the
 * language. A link to a place of this same page keeps the neutral address, which is the one in the bar: the browser jumps there without a load.
 */
export function followLinks(target: Document): () => void {
	const linkOf = ({ target: node }: Event) => (node instanceof Element ? node.closest<HTMLAnchorElement>('a[href]') : null);
	const reach = (event: Event) => {
		const link = linkOf(event);
		if (link && read()) dress(link);
	};
	const follow = (event: Event) => {
		const link = linkOf(event);
		const own = link && behind.get(link);
		if (!own || (link.hash && link.pathname === location.pathname)) return;
		link.setAttribute('href', own);
		setTimeout(() => dress(link));
	};
	const listened = [['pointerover', reach], ['focusin', reach], ['click', follow], ['auxclick', follow]] as const;
	for (const [name, act] of listened) target.addEventListener(name, act, { capture: true });
	return () => {
		for (const [name, act] of listened) target.removeEventListener(name, act, { capture: true });
	};
}
