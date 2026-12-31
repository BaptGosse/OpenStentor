import { chooseLanguage } from './choose.ts';

/**
 * A neutral address is the English one: it is shown to each visitor in their own language. The script of the head is told, for the page it
 * is in, the languages that have it, written as a list: `fr,de:guides/leitfaden/` names French, whose address is the English one behind the
 * code (`/fr/` + the page), and German, whose address has its own slug.
 */
export const named = (told: string): string[] => told.split(',').filter(Boolean).map((item) => item.split(':')[0] ?? '');

/** The address of the page in a language, from what the script is told and the English address without its first slash. */
export function addressIn(told: string, code: string, here: string): string {
	const own = told.split(',').find((item) => item.startsWith(`${code}:`));
	return `/${code}/${own ? own.slice(code.length + 1) : here}`;
}

/** What the script of a neutral page is told, from the address of the page in each language that has it. */
export function tell(alternates: Record<string, string>, fallback = 'en'): string {
	const here = alternates[fallback] ?? '/';
	return Object.entries(alternates)
		.filter(([code]) => code !== fallback)
		.map(([code, path]) => (path === `/${code}${here}` ? code : `${code}:${path.slice(code.length + 2)}`))
		.join(',');
}

/**
 * The neutral address to show in the bar of a page that has an address of its own language, or null when the neutral address would not show
 * this same page to this same visitor: a reload would then change the language, and the address stays.
 */
export function neutralOf(
	code: string,
	alternates: Record<string, string> | undefined,
	remembered: string | null,
	preferences: readonly string[],
	languages: readonly { code: string }[],
	fallback = 'en'
): string | null {
	const neutral = alternates?.[fallback];
	if (!neutral || code === fallback) return null;
	const offered = Object.keys(alternates).filter((other) => other !== fallback);
	return chooseLanguage(preferences, offered, remembered, languages, fallback) === code ? neutral : null;
}

/** The neutral address of a link to a page of this language, or null for any other link. `own` gives those that are not the English one behind the code. */
export function neutralLink(path: string, code: string, own: Record<string, string>, fallback = 'en'): string | null {
	if (code === fallback || !path.startsWith(`/${code}/`)) return null;
	return own[path] ?? path.slice(code.length + 1);
}
