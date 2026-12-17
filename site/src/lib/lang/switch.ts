import { keep } from '#lib/keep.ts';
import { LANGUAGE_KEY } from './choose.ts';

/**
 * What a click on a language does: the choice is kept, and the same page is shown in it, at the same anchor. It is not one more page: Back
 * leads to the page before, not to this one in the former language. With a key held down the browser opens its own tab, as for any link.
 */
export function switchTo(code: string, event: MouseEvent): void {
	keep(LANGUAGE_KEY, code);
	const link = event.currentTarget;
	if (!(link instanceof HTMLAnchorElement)) return;
	if (location.hash) link.hash = location.hash;
	if (event.button || event.ctrlKey || event.metaKey || event.shiftKey || event.altKey) return;
	event.preventDefault();
	if (link.href === location.href) location.reload();
	else location.replace(link.href);
}
