import { abbreviations, apostrophe, chinese, compose, french, hang, quotes, spacedDash, unit, type Rule } from './typography.ts';

/** One language of the site. Adding a language is one line here and one folder next to this file. */
export interface Language {
	/** The folder, and the first part of every address but the default language's. */
	code: string;
	/** Its name, in itself. */
	name: string;
	/** BCP 47 tag of `lang` attributes and `hreflang`. */
	tag: string;
	/** Locale of `og:locale`. */
	locale: string;
	/** Locale of the numbers and dates, and so the region of its formats. */
	formats: string;
	dir: 'ltr' | 'rtl';
	/** Which letters it is written with: it picks the font. */
	script: 'latin' | 'cyrillic' | 'han';
	/** Whether the browser may cut long words at the end of a line. */
	hyphens: boolean;
	/** The symbols of kilo, mega and byte after a number. */
	/** The flag, a file of `assets/flags`, which the application will use too. */
	flag?: string;
	size: { kilo: string; mega: string; byte: string };
	/** What sets a text right for it. */
	typo: Rule;
}

const bytes = { kilo: 'k', mega: 'M', byte: 'B' };

const REAL: Language[] = [
	{ code: 'en', flag: 'gb', name: 'English', tag: 'en', locale: 'en_GB', formats: 'en-GB', dir: 'ltr', script: 'latin', hyphens: true, size: bytes, typo: unit },
	{ code: 'fr', flag: 'fr', name: 'Français', tag: 'fr', locale: 'fr_FR', formats: 'fr-FR', dir: 'ltr', script: 'latin', hyphens: true, size: { ...bytes, byte: 'o' }, typo: french },
	{
		code: 'de',
		flag: 'de',
		name: 'Deutsch',
		tag: 'de',
		locale: 'de_DE',
		formats: 'de-DE',
		dir: 'ltr',
		script: 'latin',
		hyphens: true,
		size: bytes,
		typo: compose(quotes('„', '“'), apostrophe, abbreviations(['z. B.', 'd. h.', 'u. a.', 'u. U.', 'i. d. R.', 'bzw.', 'ca.', 'ggf.', 'usw.', 'vgl.']), unit)
	},
	{ code: 'nl', flag: 'nl', name: 'Nederlands', tag: 'nl', locale: 'nl_NL', formats: 'nl-NL', dir: 'ltr', script: 'latin', hyphens: true, size: bytes, typo: compose(quotes('‘', '’'), apostrophe, abbreviations(['o.a.', 'b.v.', 'd.w.z.', 'bijv.', 'enz.', 'ca.', 'nr.']), unit) },
	{ code: 'it', flag: 'it', name: 'Italiano', tag: 'it', locale: 'it_IT', formats: 'it-IT', dir: 'ltr', script: 'latin', hyphens: true, size: bytes, typo: compose(quotes('«', '»'), apostrophe, unit) },
	{ code: 'es', flag: 'es', name: 'Español', tag: 'es', locale: 'es_ES', formats: 'es-ES', dir: 'ltr', script: 'latin', hyphens: true, size: bytes, typo: compose(quotes('«', '»'), apostrophe, unit) },
	{ code: 'zh', flag: 'cn', name: '简体中文', tag: 'zh-Hans', locale: 'zh_CN', formats: 'zh-CN', dir: 'ltr', script: 'han', hyphens: false, size: bytes, typo: chinese },
	{
		code: 'ru',
		flag: 'ru',
		name: 'Русский',
		tag: 'ru',
		locale: 'ru_RU',
		formats: 'ru-RU',
		dir: 'ltr',
		script: 'cyrillic',
		hyphens: true,
		size: { kilo: 'К', mega: 'М', byte: 'Б' },
		typo: compose(quotes('«', '»'), apostrophe, spacedDash, hang(['в', 'во', 'к', 'ко', 'с', 'со', 'у', 'о', 'об', 'и', 'а', 'но', 'на', 'по', 'до', 'за', 'из', 'от', 'не', 'ни', 'то', 'для', 'без', 'при', 'про', 'над', 'под', 'что', 'как']), unit)
	},
	{ code: 'da', flag: 'dk', name: 'Dansk', tag: 'da', locale: 'da_DK', formats: 'da-DK', dir: 'ltr', script: 'latin', hyphens: true, size: bytes, typo: compose(quotes('»', '«'), apostrophe, abbreviations(['f.eks.', 'bl.a.', 'dvs.', 'osv.', 'ca.', 'evt.', 'mht.']), unit) }
];

/** A language that exists only to try the layout: texts longer by a third, with accents. It is never in the real list. */
const PSEUDO: Language = { code: 'qps', name: 'Ƥśéüđó', tag: 'qps-ploc', locale: 'en_GB', formats: 'en-GB', dir: 'ltr', script: 'latin', hyphens: true, size: bytes, typo: unit };

/** `PSEUDO=1 bun run build` adds the pseudo-language. Nothing else does. */
export const LANGUAGES: readonly Language[] = process.env['PSEUDO'] === '1' ? [...REAL, PSEUDO] : REAL;

export type Code = string;
export const DEFAULT: Code = 'en';

export const CODES: readonly Code[] = LANGUAGES.map(({ code }) => code);
/** The languages whose addresses start with their code. */
export const PREFIXED: readonly Code[] = CODES.filter((code) => code !== DEFAULT);

export const isCode = (value: string | undefined): value is Code => value !== undefined && CODES.includes(value);

export function language(code: Code): Language {
	const found = LANGUAGES.find((entry) => entry.code === code) ?? LANGUAGES.find((entry) => entry.code === DEFAULT);
	if (!found) throw new Error('The default language is missing from the list.');
	return found;
}

/** The part of an address that comes before the page, `''` for the default language. */
export const prefix = (code: Code): string => (code === DEFAULT ? '' : `/${code}`);

/** The language of an address, as a path without the base path of a preview: the one its first part names, else the default. */
export function codeOf(path: string): Code {
	const first = path.split('/')[1];
	return first !== undefined && PREFIXED.includes(first) ? first : DEFAULT;
}
