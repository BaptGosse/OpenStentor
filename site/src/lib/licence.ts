/** The answer to a case of reuse: without asking, without asking on a condition, or only with written permission. */
export type Verdict = 'yes' | 'if' | 'ask';

/** The cases of the licence page, in the order shown. Each answer follows `TRADEMARKS.md` and the MPL 2.0, whatever the language. */
export const EXAMPLES = {
	use: 'yes',
	package: 'yes',
	video: 'yes',
	article: 'if',
	fork: 'if',
	file: 'if',
	support: 'if',
	renamed: 'ask',
	sell: 'ask',
	approved: 'ask',
	signs: 'ask'
} as const satisfies Record<string, Verdict>;

export type ExampleId = keyof typeof EXAMPLES;

/** Who holds the name and the signs, as `TRADEMARKS.md` says. */
export const HOLDER = 'Baptiste Gosselin';

/** The questions and answers of the steward of the licence. */
export const MPL_FAQ = 'https://www.mozilla.org/en-US/MPL/2.0/FAQ/';
