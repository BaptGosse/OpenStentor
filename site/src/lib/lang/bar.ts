import { page } from '$app/state';
import { kept } from '#lib/keep.ts';
import { chooseLanguage, LANGUAGE_KEY } from './choose.ts';
import { DEFAULT, LANGUAGES } from './languages.ts';
import { neutralOf } from './neutral.ts';
import { href } from './resolve.ts';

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
