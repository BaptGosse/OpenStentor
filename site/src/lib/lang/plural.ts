import type { Code } from './languages.ts';

/** A text that depends on a count, by the plural categories of the language: one, two, few, many, other. `other` is always needed. */
export type Plural = Partial<Record<Intl.LDMLPluralRule, string>> & { other: string };

/** Puts values where a text has `{name}`. */
export const fill = (template: string, values: Record<string, string | number>): string => template.replace(/\{(\w+)\}/g, (whole, name: string) => String(values[name] ?? whole));

/** Picks the form of a text that goes with a count, by the rules of the language, and puts the count in it as `{count}`. */
export function forms(code: Code, count: number, words: Plural): string {
	return fill(words[new Intl.PluralRules(code).select(count)] ?? words.other, { count });
}
