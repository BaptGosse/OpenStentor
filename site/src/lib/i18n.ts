import type { Lang } from '#lib/home/copy.ts';

/** Language of an address: only the pages under `/fr` are in French. */
export const langOf = (path: string, base: string): Lang => (/^\/fr(\/|$)/.test(path.slice(base.length)) ? 'fr' : 'en');

/** Puts the spaces that must not break before the French double signs, and keeps a verb with its pronoun. */
export const typo = (text: string, lang: Lang) => (lang === 'fr' ? text.replace(/(\p{L})-(?=(la|le|les|y)\b)/gu, '$1-\u2060').replace(/ ([:;?!»%])/g, ' $1').replace(/« /g, '« ').replace(/(\d) (\p{L})/gu, '$1 $2') : text);
