/** The rules that set a text right for its language, each a small function from text to text. */
export type Rule = (text: string) => string;

const NBSP = '\u00a0';
const NNBSP = '\u202f';
const WJ = '\u2060';

/** Units and symbols that keep to the number before them. */
const UNITS = '(?:dB|Hz|kHz|MHz|GHz|ms|s|min|h|kB|MB|GB|TB|Ko|Mo|Go|Ki?B|Mi?B|Gi?B|bits?|px|%|°C|V|W|mA|A|Ω)';
const NUMBER_UNIT = new RegExp(`(\\d) (${UNITS})(?![\\p{L}\\d])`, 'gu');

/** A number never ends a line before its unit. */
export const unit: Rule = (text) => text.replace(NUMBER_UNIT, `$1${NBSP}$2`);

/** Replaces straight double quotes, in pairs, by the quotes of the language, with the space they take. */
export const quotes =
	(open: string, close: string, gap = ''): Rule =>
	(text) =>
		text.replace(/"([^"\n]+)"/g, `${open}${gap}$1${gap}${close}`);

/** Replaces a straight apostrophe between two letters by the typographic one. */
export const apostrophe: Rule = (text) => text.replace(/(\p{L})'(\p{L})/gu, '$1’$2');

/** The spaces that do not break before the double signs of French, and a verb with its pronoun. */
export const french: Rule = (text) =>
	text
		.replace(/(\p{L})-(?=(la|le|les|y)\b)/gu, `$1-${WJ}`)
		.replace(/ ([:;?!»%])/g, `${NBSP}$1`)
		.replace(/« /g, `«${NBSP}`)
		.replace(/(\d) (\p{L})/gu, `$1${NBSP}$2`);

/** Abbreviations whose parts never part: z. B. and d. h. in German, o.a. in Dutch. */
export const abbreviations = (list: readonly string[]): Rule => {
	const found = list.map((word) => word.replace(/\./g, '\\.').replace(/ /g, ' ?'));
	const pattern = new RegExp(`(?<![\\p{L}])(${found.join('|')})(?![\\p{L}])`, 'gu');
	return (text) => text.replace(pattern, (match) => match.replace(/ /g, NBSP));
};

/** Keeps the short words that cannot end a line with the word after them. */
export const hang = (words: readonly string[]): Rule => {
	const pattern = new RegExp(`(?<![\\p{L}\\p{N}])(${words.join('|')}) (?=\\S)`, 'giu');
	return (text) => text.replace(pattern, `$1${NBSP}`);
};

/** A dash between words: a no-break space before it, a space after. Russian sets its speech and its definitions that way. */
export const spacedDash: Rule = (text) => text.replace(/ [-–—] /g, `${NBSP}— `);

const FULL: Record<string, string> = { ',': '，', ';': '；', ':': '：', '!': '！', '?': '？', '(': '（', ')': '）' };
const HAN = '\\p{Script=Han}\\u3000-\\u303f\\uff00-\\uffef';

/** Chinese punctuation: full-width signs after Chinese, no space between two Chinese characters, quotes “ ” ‘ ’, the dot as 。 */
export const chinese: Rule = (text) =>
	text
		.replace(new RegExp(`([${HAN}]) +(?=[${HAN}])`, 'gu'), '$1')
		.replace(new RegExp(`(?<=[${HAN}])([,;:!?()])`, 'gu'), (_, sign: string) => FULL[sign] ?? sign)
		.replace(new RegExp(`(?<=[${HAN}])\\.(?![\\p{L}\\p{N}])`, 'gu'), '。')
		.replace(/"([^"\n]+)"/g, '“$1”')
		.replace(/(?<![\p{L}\p{N}])'([^'\n]+)'(?![\p{L}\p{N}])/gu, '‘$1’');

/** Applies the rules one after the other. */
export const compose =
	(...rules: Rule[]): Rule =>
	(text) =>
		rules.reduce((value, rule) => rule(value), text);

export const SPACES = { NBSP, NNBSP, WJ } as const;
