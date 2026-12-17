import { keep } from '#lib/keep.ts';
import { LANGUAGE_KEY } from './choose.ts';

/** What a click on a language does before the browser follows the link: the choice is kept, and the anchor of the page, when there is one, goes with the reader. */
export function switchTo(code: string, event: MouseEvent): void {
	keep(LANGUAGE_KEY, code);
	if (location.hash && event.currentTarget instanceof HTMLAnchorElement) event.currentTarget.hash = location.hash;
}
