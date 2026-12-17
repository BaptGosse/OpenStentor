/** What the choice of a language needs to know of a language. This file stands alone: the script of the home page is made from it. */
export interface Choosable {
	code: string;
}

/** Where the choice is kept. */
export const LANGUAGE_KEY = 'site-language';

/** Whether a preference of the browser, such as `de-AT` or `zh-TW`, names this language: Traditional Chinese is served by the Simplified Chinese pages. */
export function matches(language: Choosable, tag: string): boolean {
	return tag.toLowerCase().split(/[-_]/)[0] === language.code;
}

/**
 * The language to show on the root address: the one the visitor chose, else the first of the browser's languages that the site offers, else the default.
 * `offered` lists the languages other than the default whose home page exists.
 */
export function chooseLanguage(preferences: readonly string[], offered: readonly string[], remembered: string | null, languages: readonly Choosable[], fallback = 'en'): string {
	if (remembered && (remembered === fallback || offered.includes(remembered))) return remembered;
	for (const tag of preferences) {
		const found = languages.find((language) => (language.code === fallback || offered.includes(language.code)) && matches(language, tag));
		if (found) return found.code;
	}
	return fallback;
}
